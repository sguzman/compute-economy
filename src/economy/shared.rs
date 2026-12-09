//! One authoritative market, one player and three bounded autonomous rivals.
use super::{Business, DailyReport, Hardware, Market, PowerRegion, SaleReport, next_market};
use crate::Error;

pub const FIRM_COUNT: usize = 4;
/// Daily maximum issuance of fictional coin units.
pub const DAILY_COIN_LIMIT: i64 = 100;
pub const INITIAL_EXCHANGE_COINS: i64 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Calibration {
    pub inference_price: i64,
    pub inference_demand: i64,
    pub entry_price: i64,
    pub coin_limit: i64,
}

impl Calibration {
    pub const BASELINE: Self = Self {
        inference_price: 100,
        inference_demand: 100,
        entry_price: 100,
        coin_limit: DAILY_COIN_LIMIT,
    };

    pub const SELECTED: Self = Self {
        inference_price: 160,
        inference_demand: 300,
        entry_price: 60,
        coin_limit: 200,
    };

    fn quote(self, mut market: Market) -> Market {
        market.inference_cents_per_unit =
            market.inference_cents_per_unit * self.inference_price / 100;
        market.inference_demand = market.inference_demand * self.inference_demand / 100;
        market
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    Mining,
    Inference,
    Adaptive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum News {
    Acquisition { firm: usize, price: i64 },
    Expansion { firm: usize, hardware: Hardware },
    Insolvency { firm: usize, unpaid: i64 },
    InferenceCompetition { requested: i64, served: i64 },
    MiningCompetition { work: i64, coins: i64 },
    PowerPrice { previous: i64, current: i64 },
    CoinPrice { previous: i64, current: i64 },
    MarketShock { active: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewsItem {
    pub day: u64,
    pub event: News,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldReport {
    pub day: u64,
    pub benchmark: Market,
    /// Player, mining specialist, inference specialist, adaptive rival.
    /// Insolvent firms do not receive another settlement.
    pub settlements: [Option<DailyReport>; FIRM_COUNT],
    pub inference_requested: i64,
    pub inference_served: i64,
    pub mining_work: i64,
    pub coins_issued: i64,
    pub coin_rewards: [i64; FIRM_COUNT],
    pub dividends: [i64; FIRM_COUNT],
    pub rival_expansion: [Option<Hardware>; FIRM_COUNT],
    pub news: Vec<NewsItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    day: u64,
    calibration: Calibration,
    scheduled_shock: bool,
    rng: u64,
    benchmark: Market,
    previous_mining_work: i64,
    exchange_coins: i64,
    firms: [Business; FIRM_COUNT],
    owned: [bool; FIRM_COUNT],
    acquisition_costs: [i64; FIRM_COUNT],
    recent_news: Vec<NewsItem>,
}

fn regional_market(benchmark: Market, region: PowerRegion) -> Market {
    Market {
        power_cents_per_kwh: region.tariff(benchmark.power_cents_per_kwh),
        ..benchmark
    }
}

/// Capacity-proportional allocation with deterministic rotating residual
/// priority. No firm can receive more work than requested.
fn distribute(requests: [i64; FIRM_COUNT], demand: i64, day: u64) -> [i64; FIRM_COUNT] {
    let total: i64 = requests.iter().sum();
    if total <= demand {
        return requests;
    }
    let mut result = requests.map(|request| request * demand / total);
    let mut remaining = demand - result.iter().sum::<i64>();
    for offset in 0..FIRM_COUNT {
        let index = ((day % FIRM_COUNT as u64) as usize + offset) % FIRM_COUNT;
        if remaining > 0 && result[index] < requests[index] {
            result[index] += 1;
            remaining -= 1;
        }
    }
    debug_assert_eq!(remaining, 0);
    result
}

impl World {
    pub fn new(capital: i64, seed: u64, region: PowerRegion) -> Result<Self, Error> {
        Self::with_calibration(capital, seed, region, Calibration::BASELINE)
    }

    pub(crate) fn with_calibration(
        capital: i64,
        seed: u64,
        region: PowerRegion,
        calibration: Calibration,
    ) -> Result<Self, Error> {
        let mut rng = seed;
        let benchmark = calibration.quote(next_market(&mut rng));
        let mut firms = [
            Business::new_in_region(capital, seed, region)?,
            Business::new_in_region(1_000_000, seed, PowerRegion::LowCost)?,
            Business::new_in_region(1_000_000, seed, PowerRegion::Standard)?,
            Business::new_in_region(1_000_000, seed, PowerRegion::HighCapacity)?,
        ];
        for firm in &mut firms {
            firm.entry_price_percent = calibration.entry_price;
        }
        firms[1].buy(Hardware::Entry, 4)?;
        firms[2].buy(Hardware::Balanced, 2)?;
        firms[3].buy(Hardware::Efficient, 1)?;
        for firm in &mut firms {
            firm.market = regional_market(benchmark, firm.region());
        }
        Ok(Self {
            day: 0,
            calibration,
            scheduled_shock: false,
            rng,
            benchmark,
            previous_mining_work: 0,
            exchange_coins: INITIAL_EXCHANGE_COINS,
            firms,
            owned: [true, false, false, false],
            acquisition_costs: [0; FIRM_COUNT],
            recent_news: Vec::new(),
        })
    }

    pub(crate) fn enable_market_shock(&mut self) {
        self.scheduled_shock = true;
    }

    /// Quotes for settlements 8 through 21 are shocked.
    pub fn shock_active(&self) -> bool {
        self.scheduled_shock && (7..21).contains(&self.day)
    }

    pub fn coin_limit(&self) -> i64 {
        self.calibration.coin_limit
    }

    pub fn benchmark(&self) -> Market {
        self.benchmark
    }

    pub fn previous_mining_work(&self) -> i64 {
        self.previous_mining_work
    }

    pub fn firms(&self) -> &[Business; FIRM_COUNT] {
        &self.firms
    }

    pub fn recent_news(&self) -> &[NewsItem] {
        &self.recent_news
    }

    fn publish(&mut self, item: NewsItem) {
        const LIMIT: usize = 64;
        if self.recent_news.len() == LIMIT {
            self.recent_news.remove(0);
        }
        self.recent_news.push(item);
    }

    pub fn owns(&self, index: usize) -> bool {
        self.owned.get(index).copied().unwrap_or(false)
    }

    /// Cash plus resale equipment and coin value, less liabilities, with a
    /// modest control premium. External shareholders receive the price.
    pub fn valuation(&self, index: usize) -> Result<i64, Error> {
        let firm = self.firms.get(index).ok_or(Error::InvalidCompany)?;
        let accounts = firm.accounts();
        let equipment: i128 = [Hardware::Entry, Hardware::Balanced, Hardware::Efficient]
            .into_iter()
            .map(|tier| i128::from(firm.inventory(tier).resale_cents))
            .sum();
        let coins = i128::from(firm.coins()) * i128::from(self.benchmark.mining_cents_per_unit);
        let net = i128::from(accounts.cash()) + equipment + coins
            - i128::from(accounts.debt())
            - i128::from(accounts.payable());
        i64::try_from((net.max(0) * 110 / 100).max(10_000)).map_err(|_| Error::Overflow)
    }

    pub fn acquire(&mut self, index: usize) -> Result<i64, Error> {
        if index == 0 || index >= FIRM_COUNT {
            return Err(Error::InvalidCompany);
        }
        if self.owned[index] {
            return Err(Error::AlreadyOwned);
        }
        if self.firms[0].insolvent() || self.firms[index].insolvent() {
            return Err(Error::Insolvent);
        }
        let price = self.valuation(index)?;
        if self.firms[0].accounts.cash < price {
            return Err(Error::InsufficientCash);
        }
        let investment = super::add(self.firms[0].accounts.investment, price)?;
        self.firms[0].accounts.cash -= price;
        self.firms[0].accounts.investment = investment;
        self.owned[index] = true;
        self.acquisition_costs[index] = price;
        self.publish(NewsItem {
            day: self.day,
            event: News::Acquisition { firm: index, price },
        });
        Ok(price)
    }

    /// Parent book equity plus subsidiary book equity, eliminating the
    /// acquisition carrying value. No goodwill revaluation is implied.
    pub fn group_net_assets(&self) -> i128 {
        let equity = |firm: &Business| {
            let a = firm.accounts();
            i128::from(a.cash())
                + i128::from(a.equipment())
                + i128::from(a.coin_book())
                + i128::from(a.investment())
                - i128::from(a.debt())
                - i128::from(a.payable())
        };
        let mut total = equity(&self.firms[0]);
        for index in 1..FIRM_COUNT {
            if self.owned[index] {
                total += equity(&self.firms[index]) - i128::from(self.acquisition_costs[index]);
            }
        }
        total
    }

    pub fn buy(&mut self, tier: Hardware, count: i64) -> Result<(), Error> {
        self.firms[0].buy(tier, count)
    }

    pub fn sell(&mut self, tier: Hardware, count: i64) -> Result<SaleReport, Error> {
        self.firms[0].sell(tier, count)
    }

    pub fn allocate(&mut self, mining_percent: u8) -> Result<(), Error> {
        self.firms[0].allocate(mining_percent)
    }

    pub fn sign_fixed_power_contract(&mut self) -> Result<(), Error> {
        self.firms[0].sign_fixed_power_contract()
    }

    pub fn exchange_coins(&self) -> i64 {
        self.exchange_coins
    }

    pub fn borrow(&mut self, cents: i64) -> Result<(), Error> {
        self.firms[0].borrow(cents)
    }

    pub fn repay(&mut self, cents: i64) -> Result<(), Error> {
        self.firms[0].repay(cents)
    }

    pub fn set_agent_slots(&mut self, slots: u8) -> Result<(), Error> {
        self.firms[0].set_agent_slots(slots)
    }

    pub fn retain_mining_rewards(&mut self, retain: bool) -> Result<(), Error> {
        if self.firms[0].insolvent() {
            return Err(Error::Insolvent);
        }
        self.firms[0].retain_mining_rewards = retain;
        Ok(())
    }

    pub fn buy_coins(&mut self, count: i64) -> Result<(), Error> {
        if count < 0 {
            return Err(Error::NegativeAmount);
        }
        if count > self.exchange_coins {
            return Err(Error::InsufficientInventory);
        }
        self.firms[0].buy_coins(count, self.benchmark.mining_cents_per_unit)?;
        self.exchange_coins -= count;
        Ok(())
    }

    pub fn sell_coins(&mut self, count: i64) -> Result<i64, Error> {
        if count < 0 {
            return Err(Error::NegativeAmount);
        }
        let exchange = super::add(self.exchange_coins, count)?;
        let proceeds = self.firms[0].sell_coins(count, self.benchmark.mining_cents_per_unit)?;
        self.exchange_coins = exchange;
        Ok(proceeds)
    }

    pub fn advance(&mut self) -> Result<WorldReport, Error> {
        if self.firms[0].insolvent() {
            return Err(Error::Insolvent);
        }
        let mut updated = self.clone();
        let day = updated.day.checked_add(1).ok_or(Error::Overflow)?;
        let mut rival_expansion = [None; FIRM_COUNT];
        for (index, (firm, policy)) in updated.firms[1..]
            .iter_mut()
            .zip([Policy::Mining, Policy::Inference, Policy::Adaptive])
            .enumerate()
        {
            if !firm.insolvent() {
                let allocation = match policy {
                    Policy::Mining => 100,
                    Policy::Inference => 0,
                    Policy::Adaptive => {
                        let limit = self.calibration.coin_limit;
                        if self.benchmark.mining_cents_per_unit * limit
                            / self.previous_mining_work.max(limit)
                            >= self.benchmark.inference_cents_per_unit
                        {
                            100
                        } else {
                            25
                        }
                    }
                };
                firm.allocate(allocation)?;
                // Review expansion weekly, never borrow or consume the reserve.
                // Require a positive accumulated operating result before growing.
                if day.is_multiple_of(7) && firm.accounts().profit() > 0 {
                    let tier = match policy {
                        Policy::Mining => Hardware::Entry,
                        Policy::Inference => Hardware::Balanced,
                        Policy::Adaptive => Hardware::Efficient,
                    };
                    let fits_grid =
                        firm.installed_watts()? + tier.watts() <= firm.region().grid_limit_watts();
                    if firm.accounts().cash() >= firm.purchase_price(tier) + 200_000
                        && fits_grid
                        && firm.capacity()? < 240
                    {
                        firm.buy(tier, 1)?;
                        rival_expansion[index + 1] = Some(tier);
                    }
                }
                // Review agent subscriptions weekly after enough operating history.
                if day.is_multiple_of(7) {
                    let capacity = firm.capacity()?;
                    let available = capacity - capacity * i64::from(allocation) / 100;
                    let slots = if firm.accounts().cash() >= 200_000 {
                        (available.min(self.benchmark.inference_demand) / 4).min(10) as u8
                    } else {
                        0
                    };
                    firm.set_agent_slots(slots)?;
                }
            }
        }

        let mut requests = [0; FIRM_COUNT];
        let mut mining = [0; FIRM_COUNT];
        for (index, firm) in updated.firms.iter().enumerate() {
            if !firm.insolvent() {
                let capacity = firm.capacity()?;
                mining[index] = capacity * i64::from(firm.mining_percent) / 100;
                requests[index] = capacity - mining[index];
            }
        }
        let quotas = distribute(requests, self.benchmark.inference_demand, self.day);
        let coin_rewards = distribute(mining, self.calibration.coin_limit, self.day);
        let mut settlements = [None; FIRM_COUNT];
        for (index, firm) in updated.firms.iter_mut().enumerate() {
            if !firm.insolvent() {
                firm.market = regional_market(self.benchmark, firm.region());
                // Business::advance uses the firm's awarded quota, not the
                // economy-wide demand. The report benchmark retains total demand.
                firm.market.inference_demand = quotas[index];
                settlements[index] =
                    Some(firm.advance_with_mining_reward(Some(coin_rewards[index]))?);
            }
        }
        // Only positive daily cash surplus is distributable; preserve a
        // $1,000 subsidiary reserve. External owners receive no modeled dividend.
        let mut dividends = [0; FIRM_COUNT];
        for index in 1..FIRM_COUNT {
            if updated.owned[index]
                && !updated.firms[index].insolvent()
                && !updated.firms[0].insolvent()
            {
                let firm = &mut updated.firms[index];
                if let Some(settlement) = settlements[index] {
                    let surplus = settlement.cash - self.firms[index].accounts.cash;
                    let dividend = (surplus.max(0) / 2).min((firm.accounts.cash - 100_000).max(0));
                    firm.accounts.cash -= dividend;
                    firm.accounts.distributions =
                        super::add(firm.accounts.distributions, dividend)?;
                    dividends[index] = dividend;
                }
            }
        }
        let dividend_income = dividends.iter().sum();
        updated.firms[0].accounts.cash =
            super::add(updated.firms[0].accounts.cash, dividend_income)?;
        updated.firms[0].accounts.revenue =
            super::add(updated.firms[0].accounts.revenue, dividend_income)?;
        let mut report = WorldReport {
            day,
            benchmark: self.benchmark,
            settlements,
            mining_work: mining.iter().sum(),
            coins_issued: coin_rewards.iter().sum(),
            coin_rewards,
            dividends,
            rival_expansion,
            news: Vec::new(),
            inference_requested: requests.iter().sum(),
            inference_served: settlements
                .iter()
                .flatten()
                .map(|r| r.inference_units)
                .sum(),
        };
        let retained: i64 = settlements.iter().flatten().map(|r| r.coins_retained).sum();
        updated.exchange_coins =
            super::add(updated.exchange_coins, report.coins_issued - retained)?;
        updated.day = day;
        updated.previous_mining_work = report.mining_work;
        updated.benchmark = updated.calibration.quote(next_market(&mut updated.rng));
        if updated.shock_active() {
            updated.benchmark.power_cents_per_kwh += 60;
            updated.benchmark.mining_cents_per_unit =
                (updated.benchmark.mining_cents_per_unit / 2).max(1);
            updated.benchmark.inference_demand = (updated.benchmark.inference_demand / 2).max(1);
        }
        if updated.shock_active() != self.shock_active() {
            report.news.push(NewsItem {
                day,
                event: News::MarketShock {
                    active: updated.shock_active(),
                },
            });
        }
        for (index, expansion) in rival_expansion.iter().enumerate() {
            if let Some(hardware) = expansion {
                report.news.push(NewsItem {
                    day,
                    event: News::Expansion {
                        firm: index,
                        hardware: *hardware,
                    },
                });
            }
            if let Some(settlement) = settlements[index]
                && settlement.unpaid > 0
            {
                report.news.push(NewsItem {
                    day,
                    event: News::Insolvency {
                        firm: index,
                        unpaid: settlement.unpaid,
                    },
                });
            }
        }
        if report.inference_requested > report.inference_served {
            report.news.push(NewsItem {
                day,
                event: News::InferenceCompetition {
                    requested: report.inference_requested,
                    served: report.inference_served,
                },
            });
        }
        if report.mining_work > report.coins_issued {
            report.news.push(NewsItem {
                day,
                event: News::MiningCompetition {
                    work: report.mining_work,
                    coins: report.coins_issued,
                },
            });
        }
        let power = self.benchmark.power_cents_per_kwh;
        let next_power = updated.benchmark.power_cents_per_kwh;
        if (next_power - power).abs() >= 10 {
            report.news.push(NewsItem {
                day,
                event: News::PowerPrice {
                    previous: power,
                    current: next_power,
                },
            });
        }
        let coin = self.benchmark.mining_cents_per_unit;
        let next_coin = updated.benchmark.mining_cents_per_unit;
        if (next_coin - coin).abs() >= 5 {
            report.news.push(NewsItem {
                day,
                event: News::CoinPrice {
                    previous: coin,
                    current: next_coin,
                },
            });
        }
        for item in &report.news {
            updated.publish(*item);
        }
        for firm in &mut updated.firms {
            if !firm.insolvent() {
                firm.market = regional_market(updated.benchmark, firm.region());
            }
        }
        *self = updated;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocation_conserves_demand_and_rotates_ties() {
        assert_eq!(distribute([10, 0, 20, 0], 100, 0), [10, 0, 20, 0]);
        assert_eq!(distribute([10; 4], 3, 0), [1, 1, 1, 0]);
        assert_eq!(distribute([10; 4], 3, 1), [0, 1, 1, 1]);
        assert_eq!(distribute([0; 4], 0, 0), [0; 4]);
    }

    #[test]
    fn news_reports_actual_events_and_retains_bounded_history() {
        let mut world = World::new(3_000_000, 42, PowerRegion::Standard).unwrap();
        let price = world.acquire(2).unwrap();
        assert_eq!(
            world.recent_news(),
            &[NewsItem {
                day: 0,
                event: News::Acquisition { firm: 2, price },
            }]
        );
        world.buy(Hardware::Efficient, 3).unwrap();
        world.allocate(100).unwrap();
        let mut replay = world.clone();
        for _ in 0..100 {
            let report = world.advance().unwrap();
            assert_eq!(report, replay.advance().unwrap());
            assert_eq!(world, replay);
            assert!(report.news.contains(&NewsItem {
                day: report.day,
                event: News::MiningCompetition {
                    work: report.mining_work,
                    coins: report.coins_issued,
                },
            }));
            for item in &report.news {
                match item.event {
                    News::Expansion { firm, hardware } => {
                        assert_eq!(report.rival_expansion[firm], Some(hardware));
                    }
                    News::Insolvency { firm, unpaid } => {
                        assert_eq!(report.settlements[firm].unwrap().unpaid, unpaid);
                    }
                    News::InferenceCompetition { requested, served } => {
                        assert_eq!(requested, report.inference_requested);
                        assert_eq!(served, report.inference_served);
                    }
                    News::MiningCompetition { work, coins } => {
                        assert_eq!(work, report.mining_work);
                        assert_eq!(coins, report.coins_issued);
                    }
                    News::PowerPrice { previous, current } => {
                        assert_eq!(previous, report.benchmark.power_cents_per_kwh);
                        assert_eq!(current, world.benchmark().power_cents_per_kwh);
                    }
                    News::CoinPrice { previous, current } => {
                        assert_eq!(previous, report.benchmark.mining_cents_per_unit);
                        assert_eq!(current, world.benchmark().mining_cents_per_unit);
                    }
                    News::MarketShock { .. } => panic!("not a sandbox event"),
                    News::Acquisition { .. } => panic!("not a daily settlement event"),
                }
            }
            assert!(world.recent_news().len() <= 64);
        }
        assert_eq!(world.recent_news().len(), 64);
    }

    #[test]
    fn rival_expansion_and_agents_follow_bounded_weekly_policy() {
        let mut world = World::new(1_000_000, 42, PowerRegion::Standard).unwrap();
        // Force profitable preceding days using actual settlements.
        for _ in 0..6 {
            world.benchmark.power_cents_per_kwh = 5;
            world.benchmark.mining_cents_per_unit = 24;
            world.benchmark.inference_cents_per_unit = 20;
            world.benchmark.inference_demand = 100;
            let report = world.advance().unwrap();
            assert_eq!(report.rival_expansion, [None; FIRM_COUNT]);
        }
        world.benchmark.power_cents_per_kwh = 5;
        world.benchmark.mining_cents_per_unit = 24;
        world.benchmark.inference_cents_per_unit = 20;
        world.benchmark.inference_demand = 100;
        let mut replay = world.clone();
        let report = world.advance().unwrap();
        assert_eq!(report, replay.advance().unwrap());
        assert_eq!(world, replay);
        assert_eq!(report.rival_expansion[1], Some(Hardware::Entry));
        assert_eq!(report.rival_expansion[2], Some(Hardware::Balanced));
        assert_eq!(world.firms()[1].agent_slots(), 0);
        assert_eq!(world.firms()[2].agent_slots(), 10);
        for firm in world.firms() {
            assert!(firm.accounts().balanced());
            assert!(firm.installed_watts().unwrap() <= firm.region().grid_limit_watts());
        }
    }

    #[test]
    fn acquisition_preserves_books_and_eliminates_parent_investment() {
        let mut world = World::new(3_000_000, 42, PowerRegion::Standard).unwrap();
        let price = world.valuation(2).unwrap();
        let cash = world.firms()[0].accounts().cash();
        let subsidiary = world.firms()[2].clone();
        assert_eq!(world.acquire(2).unwrap(), price);
        assert!(world.owns(2));
        assert_eq!(world.firms()[2], subsidiary);
        assert_eq!(world.firms()[0].accounts().cash(), cash - price);
        assert_eq!(world.firms()[0].accounts().investment(), price);
        assert_eq!(
            world.group_net_assets(),
            i128::from(cash - price + 1_000_000)
        );
        let before = world.clone();
        assert_eq!(world.acquire(2), Err(Error::AlreadyOwned));
        assert_eq!(world.acquire(0), Err(Error::InvalidCompany));
        assert_eq!(world.acquire(FIRM_COUNT), Err(Error::InvalidCompany));
        assert_eq!(world, before);
        world.benchmark.power_cents_per_kwh = 5;
        world.benchmark.inference_cents_per_unit = 20;
        world.benchmark.inference_demand = 100;
        let report = world.advance().unwrap();
        assert!(report.dividends[2] > 0);
        assert_eq!(report.dividends[1], 0);
        assert_eq!(report.dividends[3], 0);
        assert_eq!(
            world.firms()[0].accounts().cash(),
            cash - price + report.dividends[2]
        );
        assert!(world.firms().iter().all(|firm| firm.accounts().balanced()));
    }

    #[test]
    fn unaffordable_acquisition_is_atomic() {
        let mut world = World::new(1_000, 42, PowerRegion::Standard).unwrap();
        let before = world.clone();
        assert_eq!(world.acquire(1), Err(Error::InsufficientCash));
        assert_eq!(world, before);
    }

    #[test]
    fn agents_do_not_multiply_shared_customer_demand() {
        let mut world = World::new(1_000_000, 42, PowerRegion::Standard).unwrap();
        world.buy(Hardware::Balanced, 1).unwrap();
        world.allocate(0).unwrap();
        world.set_agent_slots(20).unwrap();
        world.benchmark.inference_demand = 5;
        let report = world.advance().unwrap();
        let player = report.settlements[0].unwrap();
        assert_eq!(report.inference_served, 5);
        assert_eq!(player.agent_jobs, player.inference_units);
        assert!(player.agent_successes <= player.agent_jobs);
        assert_eq!(player.agent_cost, 100);
        assert!(world.firms().iter().all(|firm| firm.accounts().balanced()));
    }

    #[test]
    fn retained_rewards_and_trades_conserve_coins_and_balance() {
        let mut world = World::new(1_000_000, 42, PowerRegion::Standard).unwrap();
        world.buy(Hardware::Balanced, 1).unwrap();
        world.allocate(100).unwrap();
        world.retain_mining_rewards(true).unwrap();
        world.benchmark.mining_cents_per_unit = 10;
        world.buy_coins(7).unwrap();
        assert_eq!(world.firms()[0].accounts().coin_book(), 70);
        let before = world.clone();
        assert_eq!(
            world.buy_coins(INITIAL_EXCHANGE_COINS),
            Err(Error::InsufficientInventory)
        );
        assert_eq!(world, before);
        let report = world.advance().unwrap();
        let reward = report.coin_rewards[0];
        let player = &world.firms()[0];
        assert_eq!(player.coins(), 7 + reward);
        assert_eq!(player.accounts().coin_book(), (7 + reward) * 10);
        assert_eq!(report.settlements[0].unwrap().coins_retained, reward);
        assert_eq!(
            world.exchange_coins() + player.coins(),
            INITIAL_EXCHANGE_COINS + report.coins_issued
        );
        let before = world.clone();
        assert_eq!(
            world.sell_coins(player.coins() + 1),
            Err(Error::InsufficientInventory)
        );
        assert_eq!(world, before);
        let count = world.firms()[0].coins();
        let cash = world.firms()[0].accounts().cash();
        world.benchmark.mining_cents_per_unit = 20;
        assert_eq!(world.sell_coins(count).unwrap(), count * 20);
        assert_eq!(world.firms()[0].accounts().cash(), cash + count * 20);
        assert_eq!(world.firms()[0].accounts().coin_book(), 0);
        assert_eq!(world.firms()[0].coins(), 0);
        assert_eq!(
            world.exchange_coins(),
            INITIAL_EXCHANGE_COINS + report.coins_issued
        );
        assert!(world.firms().iter().all(|f| f.accounts().balanced()));
    }

    #[test]
    fn mining_rewards_are_capped_and_sold_at_the_market_price() {
        let mut world = World::new(1_000_000, 42, PowerRegion::Standard).unwrap();
        world.buy(Hardware::Efficient, 3).unwrap();
        world.allocate(100).unwrap();
        let report = world.advance().unwrap();
        assert!(report.mining_work > DAILY_COIN_LIMIT);
        assert_eq!(report.coins_issued, DAILY_COIN_LIMIT);
        assert!(report.coin_rewards[0] < 180);
        assert!(report.coin_rewards[1] > 0);
        for (settlement, coins) in report.settlements.iter().zip(report.coin_rewards) {
            if let Some(settlement) = settlement {
                assert!(coins <= settlement.mining_units);
                assert_eq!(
                    settlement.mining_revenue,
                    coins * report.benchmark.mining_cents_per_unit
                );
            }
        }
        assert_eq!(world.previous_mining_work(), report.mining_work);
        for firm in world.firms() {
            assert!(firm.accounts().balanced());
        }
    }

    #[test]
    fn rivals_compete_for_one_finite_pool() {
        let mut world = World::new(1_000_000, 42, PowerRegion::Standard).unwrap();
        world.buy(Hardware::Efficient, 1).unwrap();
        world.allocate(0).unwrap();
        world.benchmark.inference_demand = 20;
        let report = world.advance().unwrap();
        assert_eq!(report.inference_served, 20);
        assert!(report.inference_requested > 20);
        let player = report.settlements[0].unwrap();
        assert!(player.inference_units < 20);
        assert_eq!(report.settlements[1].unwrap().inference_units, 0);
        assert!(report.settlements[2].unwrap().inference_units > 0);
        for firm in world.firms() {
            assert!(firm.accounts().balanced());
        }
    }

    #[test]
    fn shared_market_replays_across_seeds_and_conserves_demand() {
        for seed in 0..40 {
            let mut a = World::new(1_000_000, seed, PowerRegion::Standard).unwrap();
            a.buy(Hardware::Balanced, 2).unwrap();
            let mut b = a.clone();
            for day in 0..365 {
                let allocation = (day % 101) as u8;
                a.allocate(allocation).unwrap();
                b.allocate(allocation).unwrap();
                let report = a.advance().unwrap();
                assert_eq!(report, b.advance().unwrap());
                assert_eq!(a, b);
                assert_eq!(
                    report.coins_issued,
                    report.mining_work.min(DAILY_COIN_LIMIT)
                );
                assert_eq!(
                    report.inference_served,
                    report
                        .inference_requested
                        .min(report.benchmark.inference_demand)
                );
                for (firm, settlement) in a.firms().iter().zip(report.settlements) {
                    assert!(firm.accounts().balanced());
                    if let Some(settlement) = settlement {
                        assert_eq!(
                            settlement.market.power_cents_per_kwh,
                            firm.region().tariff(report.benchmark.power_cents_per_kwh)
                        );
                        assert_eq!(
                            settlement.market.mining_cents_per_unit,
                            report.benchmark.mining_cents_per_unit
                        );
                    }
                }
                if a.firms()[0].insolvent() {
                    break;
                }
            }
        }
    }

    #[test]
    fn failed_rival_freezes_and_player_failure_is_atomic() {
        let mut world = World::new(50_000, 1, PowerRegion::Standard).unwrap();
        world.buy(Hardware::Entry, 1).unwrap();
        world.allocate(100).unwrap();
        let mut failed = Business::new_in_region(50_000, 1, PowerRegion::LowCost).unwrap();
        failed.buy(Hardware::Entry, 1).unwrap();
        failed.allocate(100).unwrap();
        failed.market.power_cents_per_kwh = 40;
        failed.market.mining_cents_per_unit = 3;
        failed.advance().unwrap();
        assert!(failed.insolvent());
        world.firms[1] = failed;
        let rival = world.firms[1].clone();
        world.benchmark.power_cents_per_kwh = 40;
        world.benchmark.mining_cents_per_unit = 3;
        let report = world.advance().unwrap();
        assert!(report.settlements[1].is_none());
        assert_eq!(world.firms[1], rival);
        assert!(world.firms[0].insolvent());
        let prior = world.clone();
        assert_eq!(world.advance(), Err(Error::Insolvent));
        assert_eq!(world, prior);
    }
}
