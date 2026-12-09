//! Versioned deterministic command journal for local saves.
use crate::Error;
use crate::economy::shared::{Calibration, World, WorldReport};
use crate::economy::{Hardware, PowerRegion};

const VERSION: &str = "CE-JOURNAL-3";
const MAX_COMMANDS: usize = 100_000;
const MAX_BYTES: usize = 4_000_000;

/// The economic rules are part of the save, not a global preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ruleset {
    Legacy,
    Calibrated,
}

impl Ruleset {
    fn calibration(self) -> Calibration {
        match self {
            Self::Legacy => Calibration::BASELINE,
            Self::Calibrated => Calibration::SELECTED,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Legacy => "Legacy economy",
            Self::Calibrated => "Calibrated economy",
        }
    }

    fn token(self) -> &'static str {
        match self {
            Self::Legacy => "legacy",
            Self::Calibrated => "calibrated",
        }
    }

    fn parse(token: &str) -> Result<Self, SaveError> {
        match token {
            "legacy" => Ok(Self::Legacy),
            "calibrated" => Ok(Self::Calibrated),
            _ => Err(SaveError::InvalidFormat),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Sandbox,
    Bootstrap,
    MarketShock,
    Consolidation,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sandbox => "Sandbox",
            Self::Bootstrap => "Bootstrap",
            Self::MarketShock => "Market Shock",
            Self::Consolidation => "Consolidation",
        }
    }

    pub fn deadline(self) -> Option<u64> {
        match self {
            Self::Sandbox => None,
            Self::Bootstrap => Some(30),
            Self::MarketShock => Some(40),
            Self::Consolidation => Some(180),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Active,
    Won,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Buy(Hardware, i64),
    Sell(Hardware, i64),
    Allocate(u8),
    Contract,
    Agents(u8),
    Retain(bool),
    BuyCoins(i64),
    SellCoins(i64),
    Borrow(i64),
    Repay(i64),
    Acquire(usize),
    Advance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveError {
    InvalidFormat,
    UnsupportedVersion,
    ChecksumMismatch,
    Limit,
    ScenarioComplete,
    Economy(Error),
}

impl From<Error> for SaveError {
    fn from(error: Error) -> Self {
        Self::Economy(error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    ruleset: Ruleset,
    mode: Mode,
    margins: std::collections::VecDeque<i128>,
    outcome: Outcome,
    capital: i64,
    seed: u64,
    region: PowerRegion,
    journal: Vec<Command>,
    world: World,
    last: Option<WorldReport>,
    history: std::collections::VecDeque<(u64, i64)>,
    quotes: std::collections::VecDeque<(u64, crate::economy::Market)>,
}

impl Session {
    pub fn new(capital: i64, seed: u64, region: PowerRegion) -> Result<Self, SaveError> {
        Self::new_with_rules(capital, seed, region, Ruleset::Calibrated)
    }

    fn new_with_rules(
        capital: i64,
        seed: u64,
        region: PowerRegion,
        ruleset: Ruleset,
    ) -> Result<Self, SaveError> {
        let world = World::with_calibration(capital, seed, region, ruleset.calibration())?;
        let quotes = std::collections::VecDeque::from([(0, world.benchmark())]);
        Ok(Self {
            ruleset,
            mode: Mode::Sandbox,
            margins: Default::default(),
            outcome: Outcome::Active,
            capital,
            seed,
            region,
            journal: Vec::new(),
            world,
            quotes,
            last: None,
            history: std::collections::VecDeque::from([(0, capital)]),
        })
    }

    pub fn bootstrap() -> Result<Self, SaveError> {
        Self::bootstrap_with_rules(Ruleset::Calibrated)
    }

    fn bootstrap_with_rules(ruleset: Ruleset) -> Result<Self, SaveError> {
        let mut session = Self::new_with_rules(1_000_000, 42, PowerRegion::LowCost, ruleset)?;
        session.mode = Mode::Bootstrap;
        Ok(session)
    }

    pub fn market_shock() -> Result<Self, SaveError> {
        let mut session = Self::new(300_000, 73, PowerRegion::Standard)?;
        session.mode = Mode::MarketShock;
        session.world.enable_market_shock();
        session.world.buy(Hardware::Efficient, 1)?;
        session.history[0].1 = session.world.firms()[0].accounts().cash();
        Ok(session)
    }

    pub fn consolidation() -> Result<Self, SaveError> {
        let mut session = Self::new(1_800_000, 91, PowerRegion::LowCost)?;
        session.mode = Mode::Consolidation;
        session.world.buy(Hardware::Efficient, 1)?;
        session.history[0].1 = session.world.firms()[0].accounts().cash();
        Ok(session)
    }

    pub fn owned_companies(&self) -> usize {
        (1..crate::economy::shared::FIRM_COUNT)
            .filter(|&index| self.world.owns(index))
            .count()
    }

    pub fn ruleset(&self) -> Ruleset {
        self.ruleset
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn outcome(&self) -> Outcome {
        self.outcome
    }

    pub fn operating_margin(&self) -> i128 {
        self.margins.iter().sum()
    }

    pub fn margin_days(&self) -> usize {
        self.margins.len()
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn last(&self) -> Option<&WorldReport> {
        self.last.as_ref()
    }

    pub fn cash_history(&self) -> &std::collections::VecDeque<(u64, i64)> {
        &self.history
    }

    pub fn quotes(&self) -> &std::collections::VecDeque<(u64, crate::economy::Market)> {
        &self.quotes
    }

    pub fn allocation(&self) -> u8 {
        self.journal
            .iter()
            .rev()
            .find_map(|command| match command {
                Command::Allocate(percent) => Some(*percent),
                _ => None,
            })
            .unwrap_or(50)
    }

    pub fn commands(&self) -> &[Command] {
        &self.journal
    }

    pub fn apply(&mut self, command: Command) -> Result<(), SaveError> {
        if self.outcome != Outcome::Active {
            return Err(SaveError::ScenarioComplete);
        }
        if self.journal.len() >= MAX_COMMANDS {
            return Err(SaveError::Limit);
        }
        match command {
            Command::Buy(tier, count) => self.world.buy(tier, count)?,
            Command::Sell(tier, count) => {
                self.world.sell(tier, count)?;
            }
            Command::Allocate(percent) => self.world.allocate(percent)?,
            Command::Contract => self.world.sign_fixed_power_contract()?,
            Command::Agents(slots) => self.world.set_agent_slots(slots)?,
            Command::Retain(retain) => self.world.retain_mining_rewards(retain)?,
            Command::BuyCoins(count) => self.world.buy_coins(count)?,
            Command::SellCoins(count) => {
                self.world.sell_coins(count)?;
            }
            Command::Borrow(cents) => self.world.borrow(cents)?,
            Command::Repay(cents) => self.world.repay(cents)?,
            Command::Acquire(index) => {
                self.world.acquire(index)?;
            }
            Command::Advance => {
                let report = self.world.advance()?;
                self.history
                    .push_back((report.day, self.world.firms()[0].accounts().cash()));
                if self.history.len() > 31 {
                    self.history.pop_front();
                }
                if let Some(r) = report.settlements[0] {
                    let margin = i128::from(r.mining_revenue)
                        + i128::from(r.inference_revenue)
                        + i128::from(r.agent_revenue)
                        - i128::from(r.energy_cost)
                        - i128::from(r.agent_cost)
                        - i128::from(r.interest_cost)
                        - i128::from(r.depreciation);
                    self.margins.push_back(margin);
                    if self.margins.len() > 7 {
                        self.margins.pop_front();
                    }
                }
                if let Some(deadline) = self.mode.deadline() {
                    let firm = &self.world.firms()[0];
                    let sustainable = self.margins.len() == 7 && self.operating_margin() > 0;
                    let won = match self.mode {
                        Mode::Sandbox => false,
                        Mode::Bootstrap => sustainable && firm.capacity()? >= 60,
                        Mode::MarketShock => {
                            report.day >= 30
                                && sustainable
                                && firm.capacity()? >= 60
                                && firm.accounts().cash() >= 50_000
                        }
                        Mode::Consolidation => {
                            report.day >= 30
                                && sustainable
                                && self.owned_companies() > 0
                                && self.world.group_net_assets() >= i128::from(self.capital)
                                && firm.accounts().cash() >= 100_000
                        }
                    };
                    self.outcome = if firm.insolvent() {
                        Outcome::Lost
                    } else if won {
                        Outcome::Won
                    } else if report.day >= deadline {
                        Outcome::Lost
                    } else {
                        Outcome::Active
                    };
                }
                self.quotes.push_back((report.day, self.world.benchmark()));
                if self.quotes.len() > 31 {
                    self.quotes.pop_front();
                }
                self.last = Some(report);
            }
        }
        if self.last.is_none() {
            self.history[0].1 = self.world.firms()[0].accounts().cash();
        }
        self.journal.push(command);
        Ok(())
    }

    pub fn encode(&self) -> String {
        use std::fmt::Write;
        let mut body = format!(
            "{VERSION}\n{} {} {} {} {}\n",
            self.capital,
            self.seed,
            region_name(self.region),
            match self.mode {
                Mode::Sandbox => "sandbox",
                Mode::Bootstrap => "bootstrap",
                Mode::MarketShock => "shock",
                Mode::Consolidation => "consolidation",
            },
            self.ruleset.token()
        );
        for command in &self.journal {
            writeln!(&mut body, "{}", command_line(*command)).expect("string write");
        }
        let checksum = checksum(body.as_bytes());
        writeln!(&mut body, "CHECK {checksum:016x}").expect("string write");
        body
    }

    pub fn decode(input: &str) -> Result<Self, SaveError> {
        if input.len() > MAX_BYTES {
            return Err(SaveError::Limit);
        }
        let input = input.strip_suffix('\n').ok_or(SaveError::InvalidFormat)?;
        let (body, check) = input.rsplit_once('\n').ok_or(SaveError::InvalidFormat)?;
        let check = check
            .strip_prefix("CHECK ")
            .ok_or(SaveError::InvalidFormat)?;
        let expected = u64::from_str_radix(check, 16).map_err(|_| SaveError::InvalidFormat)?;
        let body = format!("{body}\n");
        if checksum(body.as_bytes()) != expected {
            return Err(SaveError::ChecksumMismatch);
        }
        let mut lines = body.lines();
        let version = lines.next().ok_or(SaveError::InvalidFormat)?;
        if !matches!(version, VERSION | "CE-JOURNAL-1" | "CE-JOURNAL-2") {
            return Err(SaveError::UnsupportedVersion);
        }
        let header = lines.next().ok_or(SaveError::InvalidFormat)?;
        let fields: Vec<_> = header.split_ascii_whitespace().collect();
        let mut session = match (version, fields.as_slice()) {
            ("CE-JOURNAL-1", [capital, seed, region])
            | ("CE-JOURNAL-2", [capital, seed, region, "sandbox"]) => Self::new_with_rules(
                number(capital)?,
                number(seed)?,
                parse_region(region)?,
                Ruleset::Legacy,
            )?,
            ("CE-JOURNAL-2", ["1000000", "42", "low", "bootstrap"]) => {
                Self::bootstrap_with_rules(Ruleset::Legacy)?
            }
            (VERSION, [capital, seed, region, "sandbox", rules]) => Self::new_with_rules(
                number(capital)?,
                number(seed)?,
                parse_region(region)?,
                Ruleset::parse(rules)?,
            )?,
            (VERSION, ["1000000", "42", "low", "bootstrap", rules]) => {
                Self::bootstrap_with_rules(Ruleset::parse(rules)?)?
            }
            (VERSION, ["300000", "73", "standard", "shock", "calibrated"]) => Self::market_shock()?,
            (VERSION, ["1800000", "91", "low", "consolidation", "calibrated"]) => {
                Self::consolidation()?
            }
            _ => return Err(SaveError::InvalidFormat),
        };
        for line in lines {
            session.apply(parse_command(line)?)?;
        }
        Ok(session)
    }
}

fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

fn number<T: std::str::FromStr>(s: &str) -> Result<T, SaveError> {
    s.parse().map_err(|_| SaveError::InvalidFormat)
}

fn region_name(region: PowerRegion) -> &'static str {
    match region {
        PowerRegion::LowCost => "low",
        PowerRegion::Standard => "standard",
        PowerRegion::HighCapacity => "high",
    }
}

fn parse_region(s: &str) -> Result<PowerRegion, SaveError> {
    match s {
        "low" => Ok(PowerRegion::LowCost),
        "standard" => Ok(PowerRegion::Standard),
        "high" => Ok(PowerRegion::HighCapacity),
        _ => Err(SaveError::InvalidFormat),
    }
}

fn tier_name(tier: Hardware) -> &'static str {
    match tier {
        Hardware::Entry => "entry",
        Hardware::Balanced => "balanced",
        Hardware::Efficient => "efficient",
    }
}

fn parse_tier(s: &str) -> Result<Hardware, SaveError> {
    match s {
        "entry" => Ok(Hardware::Entry),
        "balanced" => Ok(Hardware::Balanced),
        "efficient" => Ok(Hardware::Efficient),
        _ => Err(SaveError::InvalidFormat),
    }
}

fn command_line(command: Command) -> String {
    match command {
        Command::Buy(tier, n) => format!("buy {} {n}", tier_name(tier)),
        Command::Sell(tier, n) => format!("sell {} {n}", tier_name(tier)),
        Command::Allocate(n) => format!("allocate {n}"),
        Command::Contract => "contract".into(),
        Command::Agents(n) => format!("agents {n}"),
        Command::Retain(b) => format!("retain {b}"),
        Command::BuyCoins(n) => format!("buy-coins {n}"),
        Command::SellCoins(n) => format!("sell-coins {n}"),
        Command::Borrow(n) => format!("borrow {n}"),
        Command::Repay(n) => format!("repay {n}"),
        Command::Acquire(n) => format!("acquire {n}"),
        Command::Advance => "advance".into(),
    }
}

fn parse_command(line: &str) -> Result<Command, SaveError> {
    let fields: Vec<_> = line.split_ascii_whitespace().collect();
    match fields.as_slice() {
        ["buy", tier, n] => Ok(Command::Buy(parse_tier(tier)?, number(n)?)),
        ["sell", tier, n] => Ok(Command::Sell(parse_tier(tier)?, number(n)?)),
        ["allocate", n] => Ok(Command::Allocate(number(n)?)),
        ["contract"] => Ok(Command::Contract),
        ["agents", n] => Ok(Command::Agents(number(n)?)),
        ["retain", b] => Ok(Command::Retain(number(b)?)),
        ["buy-coins", n] => Ok(Command::BuyCoins(number(n)?)),
        ["sell-coins", n] => Ok(Command::SellCoins(number(n)?)),
        ["borrow", n] => Ok(Command::Borrow(number(n)?)),
        ["repay", n] => Ok(Command::Repay(number(n)?)),
        ["acquire", n] => Ok(Command::Acquire(number(n)?)),
        ["advance"] => Ok(Command::Advance),
        _ => Err(SaveError::InvalidFormat),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn visible_forecast(session: &mut Session) {
        let best = [0, 50, 100]
            .into_iter()
            .max_by_key(|&allocation| {
                crate::presentation::OperatingPlan::estimate(session.world(), allocation)
                    .unwrap()
                    .expected_earnings
            })
            .unwrap();
        session.apply(Command::Allocate(best)).unwrap();
        session.apply(Command::Advance).unwrap();
    }

    #[test]
    fn market_shock_schedule_is_global_and_replayable() {
        let mut session = Session::market_shock().unwrap();
        let mut control =
            World::with_calibration(300_000, 73, PowerRegion::Standard, Calibration::SELECTED)
                .unwrap();
        control.buy(Hardware::Efficient, 1).unwrap();
        session.apply(Command::Contract).unwrap();
        for day in 1..=40 {
            visible_forecast(&mut session);
            control.advance().unwrap();
            let quote = session.world().benchmark();
            let normal = control.benchmark();
            let active = (7..21).contains(&day);
            assert_eq!(session.world().shock_active(), active);
            assert_eq!(
                quote.power_cents_per_kwh,
                normal.power_cents_per_kwh + if active { 60 } else { 0 }
            );
            assert_eq!(
                quote.mining_cents_per_unit,
                if active {
                    (normal.mining_cents_per_unit / 2).max(1)
                } else {
                    normal.mining_cents_per_unit
                }
            );
            assert_eq!(
                quote.inference_demand,
                if active {
                    (normal.inference_demand / 2).max(1)
                } else {
                    normal.inference_demand
                }
            );
            if day == 7 || day == 21 {
                assert!(session.last().unwrap().news.iter().any(|item| {
                    item.event == (crate::economy::shared::News::MarketShock { active })
                }));
            }
            if day == 12 {
                assert_eq!(Session::decode(&session.encode()).unwrap(), session);
                assert_eq!(
                    session.last().unwrap().settlements[0]
                        .unwrap()
                        .effective_power_cents_per_kwh,
                    24
                );
            }
            if session.outcome() != Outcome::Active {
                break;
            }
        }
        assert_eq!(session.outcome(), Outcome::Won);
        assert_eq!(Session::decode(&session.encode()).unwrap(), session);
    }

    #[test]
    fn consolidation_has_reachable_win_and_deadline_loss() {
        let mut session = Session::consolidation().unwrap();
        session.apply(Command::Acquire(2)).unwrap();
        for _ in 0..180 {
            visible_forecast(&mut session);
            if session.outcome() != Outcome::Active {
                break;
            }
        }
        assert_eq!(session.outcome(), Outcome::Won);
        assert_eq!(Session::decode(&session.encode()).unwrap(), session);
        let mut failure = Session::consolidation().unwrap();
        for _ in 0..180 {
            visible_forecast(&mut failure);
        }
        assert_eq!(failure.outcome(), Outcome::Lost);
        assert_eq!(Session::decode(&failure.encode()).unwrap(), failure);
    }

    #[test]
    fn shock_without_capacity_fails_and_cash_exhaustion_is_terminal() {
        let mut session = Session::market_shock().unwrap();
        session
            .apply(Command::Sell(Hardware::Efficient, 1))
            .unwrap();
        for _ in 0..40 {
            session.apply(Command::Advance).unwrap();
        }
        assert_eq!(session.outcome(), Outcome::Lost);
        let mut distressed = Session::market_shock().unwrap();
        distressed.apply(Command::Borrow(150_000)).unwrap();
        distressed
            .apply(Command::Buy(Hardware::Balanced, 1))
            .unwrap();
        distressed.apply(Command::Retain(true)).unwrap();
        distressed.apply(Command::Allocate(100)).unwrap();
        // Consume cash with valid coin orders, then hold mining rewards.
        let quote = distressed.world().benchmark().mining_cents_per_unit;
        let count = (distressed.world().firms()[0].accounts().cash() / quote)
            .min(distressed.world().exchange_coins());
        distressed.apply(Command::BuyCoins(count)).unwrap();
        for _ in 0..40 {
            distressed.apply(Command::Advance).unwrap();
            if distressed.outcome() != Outcome::Active {
                break;
            }
        }
        assert_eq!(distressed.outcome(), Outcome::Lost);
        assert!(distressed.world().firms()[0].insolvent());
        assert_eq!(
            distressed.apply(Command::Advance),
            Err(SaveError::ScenarioComplete)
        );
    }

    #[test]
    fn old_journals_replay_legacy_rules_and_new_games_use_calibration() {
        for body in [
            "CE-JOURNAL-1\n1000000 42 low\nbuy entry 1\nadvance\n",
            "CE-JOURNAL-2\n1000000 42 low sandbox\nbuy entry 1\nadvance\n",
        ] {
            let encoded = format!("{body}CHECK {:016x}\n", checksum(body.as_bytes()));
            let mut restored = Session::decode(&encoded).unwrap();
            let mut legacy = World::new(1_000_000, 42, PowerRegion::LowCost).unwrap();
            legacy.buy(Hardware::Entry, 1).unwrap();
            legacy.advance().unwrap();
            assert_eq!(restored.world(), &legacy);
            assert_eq!(restored.ruleset(), Ruleset::Legacy);
            assert_eq!(restored.world().coin_limit(), 100);
            assert_eq!(
                restored.world().firms()[0].purchase_price(Hardware::Entry),
                50_000
            );
            let mut roundtrip = Session::decode(&restored.encode()).unwrap();
            for _ in 0..10 {
                restored.apply(Command::Advance).unwrap();
                roundtrip.apply(Command::Advance).unwrap();
                legacy.advance().unwrap();
                assert_eq!(restored, roundtrip);
                assert_eq!(restored.world(), &legacy);
            }
        }
        let mut fresh = Session::new(1_000_000, 42, PowerRegion::LowCost).unwrap();
        assert_eq!(fresh.ruleset(), Ruleset::Calibrated);
        assert_eq!(fresh.world().coin_limit(), 200);
        fresh.apply(Command::Buy(Hardware::Entry, 1)).unwrap();
        assert_eq!(fresh.world().firms()[0].accounts().cash(), 970_000);
        assert_eq!(fresh.world().firms()[0].accounts().equipment(), 30_000);
        assert_eq!(Session::decode(&fresh.encode()).unwrap(), fresh);
    }

    #[test]
    fn old_bootstrap_journal_preserves_terminal_outcome() {
        let mut body = String::from("CE-JOURNAL-2\n1000000 42 low bootstrap\n");
        for _ in 0..30 {
            body.push_str("advance\n");
        }
        let encoded = format!("{body}CHECK {:016x}\n", checksum(body.as_bytes()));
        let restored = Session::decode(&encoded).unwrap();
        assert_eq!(restored.ruleset(), Ruleset::Legacy);
        assert_eq!(restored.outcome(), Outcome::Lost);
        assert_eq!(Session::decode(&restored.encode()).unwrap(), restored);
    }

    #[test]
    fn save_restores_complete_world_and_future() {
        let mut session = Session::new(3_000_000, 42, PowerRegion::LowCost).unwrap();
        for command in [
            Command::Buy(Hardware::Balanced, 2),
            Command::Buy(Hardware::Entry, 1),
            Command::Sell(Hardware::Entry, 1),
            Command::Borrow(50_000),
            Command::Repay(10_000),
            Command::Contract,
            Command::Agents(10),
            Command::Allocate(25),
            Command::Retain(true),
            Command::BuyCoins(10),
            Command::SellCoins(5),
            Command::Acquire(2),
        ] {
            session.apply(command).unwrap();
        }
        for _ in 0..40 {
            session.apply(Command::Advance).unwrap();
        }
        let encoded = session.encode();
        let mut restored = Session::decode(&encoded).unwrap();
        assert_eq!(restored, session);
        assert_eq!(restored.encode(), encoded);
        for _ in 0..40 {
            restored.apply(Command::Advance).unwrap();
            session.apply(Command::Advance).unwrap();
            assert_eq!(restored, session);
        }
    }

    #[test]
    fn bootstrap_can_win_and_replay_terminal_outcome() {
        let mut session = Session::bootstrap().unwrap();
        session.apply(Command::Buy(Hardware::Efficient, 1)).unwrap();
        session.apply(Command::Agents(10)).unwrap();
        // Reachability test: choose the best next settlement among allocations.
        // This is an offline test oracle, not an in-game player advantage.
        for _ in 0..30 {
            let best = (0..=100)
                .step_by(10)
                .map(|percent| {
                    let mut candidate = session.clone();
                    candidate.apply(Command::Allocate(percent)).unwrap();
                    candidate.apply(Command::Advance).unwrap();
                    candidate
                })
                .max_by_key(|candidate| candidate.operating_margin())
                .unwrap();
            session = best;
            if session.outcome() != Outcome::Active {
                break;
            }
        }
        assert_eq!(session.outcome(), Outcome::Won);
        assert_eq!(Session::decode(&session.encode()).unwrap(), session);
        assert_eq!(
            session.apply(Command::Advance),
            Err(SaveError::ScenarioComplete)
        );
    }

    #[test]
    fn bootstrap_fails_at_deadline_without_hardware() {
        let mut session = Session::bootstrap().unwrap();
        for _ in 0..30 {
            session.apply(Command::Advance).unwrap();
        }
        assert_eq!(session.outcome(), Outcome::Lost);
        assert_eq!(Session::decode(&session.encode()).unwrap(), session);
    }

    #[test]
    fn invalid_commands_and_corruption_are_rejected() {
        let mut session = Session::new(100_000, 7, PowerRegion::Standard).unwrap();
        let before = session.clone();
        assert!(session.apply(Command::Allocate(101)).is_err());
        assert!(session.apply(Command::Buy(Hardware::Efficient, 1)).is_err());
        assert_eq!(session, before);
        let save = session.encode();
        let corrupted = save.replace("100000", "100001");
        assert_eq!(
            Session::decode(&corrupted),
            Err(SaveError::ChecksumMismatch)
        );
        assert!(Session::decode(&save[..save.len() - 2]).is_err());
        let body = "CE-JOURNAL-1\n100000 7 standard\nallocate 101\n";
        let bad = format!("{body}CHECK {:016x}\n", checksum(body.as_bytes()));
        assert_eq!(
            Session::decode(&bad),
            Err(SaveError::Economy(Error::InvalidAllocation))
        );
    }
}
