//! Deterministic daily operating model. Monetary quantities are cents.
use crate::Error;

pub mod shared;

/// Provisional AI agent service economics, cents and daily job slots.
pub const MAX_AGENT_SLOTS: u8 = 20;
pub const AGENT_SLOT_COST: i64 = 5;
pub const AGENT_SUCCESS_PREMIUM: i64 = 12;
pub const AGENT_RELIABILITY_PERCENT: u64 = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hardware {
    Entry,
    Balanced,
    Efficient,
}

impl Hardware {
    pub const fn cost(self) -> i64 {
        match self {
            Self::Entry => 50_000,
            Self::Balanced => 120_000,
            Self::Efficient => 240_000,
        }
    }

    pub const fn capacity(self) -> i64 {
        match self {
            Self::Entry => 10,
            Self::Balanced => 30,
            Self::Efficient => 60,
        }
    }

    pub const fn watts(self) -> i64 {
        match self {
            Self::Entry => 250,
            Self::Balanced => 450,
            Self::Efficient => 650,
        }
    }
}

/// Individual assets preserve purchase age across mixed inventory batches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Asset {
    tier: Hardware,
    book_cents: i64,
    purchase_cents: i64,
    wear: u32,
}

impl Asset {
    fn new(tier: Hardware, purchase_cents: i64) -> Self {
        Self {
            tier,
            book_cents: purchase_cents,
            purchase_cents,
            wear: 0,
        }
    }

    // A day powered on ages equipment even when it is idle.
    fn age(&mut self) -> i64 {
        self.wear = self.wear.saturating_add(1);
        let floor = self.purchase_cents / 5;
        let daily = self.purchase_cents / 900;
        let depreciation = daily.min(self.book_cents - floor);
        self.book_cents -= depreciation;
        depreciation
    }

    fn resale_cents(self) -> i64 {
        self.book_cents * 85 / 100
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inventory {
    pub count: i64,
    pub book_cents: i64,
    pub resale_cents: i64,
    pub oldest_days: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaleReport {
    pub count: i64,
    pub proceeds: i64,
    pub book_removed: i64,
    pub loss: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Market {
    pub power_cents_per_kwh: i64,
    pub mining_cents_per_unit: i64,
    pub inference_cents_per_unit: i64,
    pub inference_demand: i64,
}

/// Provisional fixed tariff: 24 cents/kWh for 30 settlements.
/// The contract has no upfront fee and cannot be cancelled early.
pub const FIXED_TARIFF_CENTS: i64 = 24;
pub const FIXED_TERM_DAYS: u8 = 30;

/// Fictional regional profiles. Tariff adjustments and grid limits are
/// provisional game-balance parameters, not real-world market data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PowerRegion {
    LowCost,
    #[default]
    Standard,
    HighCapacity,
}

impl PowerRegion {
    pub const fn grid_limit_watts(self) -> i64 {
        match self {
            Self::LowCost => 5_000,
            Self::Standard => 20_000,
            Self::HighCapacity => 100_000,
        }
    }

    pub fn tariff(self, benchmark: i64) -> i64 {
        let adjustment = match self {
            Self::LowCost => -4,
            Self::Standard => 0,
            Self::HighCapacity => 6,
        };
        benchmark.saturating_add(adjustment).max(1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerContract {
    pub cents_per_kwh: i64,
    pub days_remaining: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Accounts {
    cash: i64,
    equipment: i64,
    coin_book: i64,
    debt: i64,
    investment: i64,
    payable: i64,
    opening_equity: i64,
    distributions: i64,
    revenue: i64,
    expense: i64,
}

impl Accounts {
    pub fn cash(&self) -> i64 {
        self.cash
    }

    pub fn equipment(&self) -> i64 {
        self.equipment
    }

    pub fn coin_book(&self) -> i64 {
        self.coin_book
    }

    pub fn investment(&self) -> i64 {
        self.investment
    }

    pub fn debt(&self) -> i64 {
        self.debt
    }

    pub fn payable(&self) -> i64 {
        self.payable
    }

    pub fn profit(&self) -> i128 {
        i128::from(self.revenue) - i128::from(self.expense)
    }

    pub fn balanced(&self) -> bool {
        i128::from(self.cash)
            + i128::from(self.equipment)
            + i128::from(self.coin_book)
            + i128::from(self.investment)
            == i128::from(self.payable)
                + i128::from(self.debt)
                + i128::from(self.opening_equity)
                + self.profit()
                - i128::from(self.distributions)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DailyReport {
    pub day: u64,
    pub market: Market,
    pub mining_units: i64,
    pub inference_units: i64,
    pub mining_revenue: i64,
    pub coins_retained: i64,
    pub inference_revenue: i64,
    pub agent_jobs: i64,
    pub agent_successes: i64,
    pub agent_revenue: i64,
    pub agent_cost: i64,
    pub interest_cost: i64,
    pub energy_cost: i64,
    pub energy_wh: i64,
    pub depreciation: i64,
    pub effective_power_cents_per_kwh: i64,
    pub cash: i64,
    pub unpaid: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Business {
    day: u64,
    rng: u64,
    market: Market,
    accounts: Accounts,
    hardware: [i64; 3],
    assets: Vec<Asset>,
    coins: i64,
    retain_mining_rewards: bool,
    agent_slots: u8,
    mining_percent: u8,
    power_contract: Option<PowerContract>,
    region: PowerRegion,
    entry_price_percent: i64,
}

fn add(a: i64, b: i64) -> Result<i64, Error> {
    a.checked_add(b).ok_or(Error::Overflow)
}

fn mul(a: i64, b: i64) -> Result<i64, Error> {
    a.checked_mul(b).ok_or(Error::Overflow)
}

fn next_random(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn next_market(state: &mut u64) -> Market {
    Market {
        power_cents_per_kwh: 5 + (next_random(state) % 36) as i64,
        mining_cents_per_unit: 3 + (next_random(state) % 22) as i64,
        inference_cents_per_unit: 8 + (next_random(state) % 13) as i64,
        inference_demand: 10 + (next_random(state) % 91) as i64,
    }
}

impl Business {
    pub fn new(capital: i64, seed: u64) -> Result<Self, Error> {
        Self::new_in_region(capital, seed, PowerRegion::Standard)
    }

    pub fn new_in_region(capital: i64, seed: u64, region: PowerRegion) -> Result<Self, Error> {
        if capital < 0 {
            return Err(Error::NegativeAmount);
        }
        let mut rng = seed;
        let mut market = next_market(&mut rng);
        market.power_cents_per_kwh = region.tariff(market.power_cents_per_kwh);
        Ok(Self {
            day: 0,
            market,
            rng,
            accounts: Accounts {
                cash: capital,
                equipment: 0,
                coin_book: 0,
                debt: 0,
                investment: 0,
                payable: 0,
                opening_equity: capital,
                distributions: 0,
                revenue: 0,
                expense: 0,
            },
            hardware: [0; 3],
            assets: Vec::new(),
            coins: 0,
            retain_mining_rewards: false,
            agent_slots: 0,
            mining_percent: 50,
            power_contract: None,
            region,
            entry_price_percent: 100,
        })
    }

    pub fn market(&self) -> Market {
        self.market
    }

    pub fn region(&self) -> PowerRegion {
        self.region
    }

    pub fn installed_watts(&self) -> Result<i64, Error> {
        let mut total = 0;
        for (tier, count) in [Hardware::Entry, Hardware::Balanced, Hardware::Efficient]
            .into_iter()
            .zip(self.hardware)
        {
            total = add(total, mul(tier.watts(), count)?)?;
        }
        Ok(total)
    }

    pub fn power_contract(&self) -> Option<PowerContract> {
        self.power_contract
    }

    pub fn effective_power_tariff(&self) -> i64 {
        self.power_contract
            .map_or(self.market.power_cents_per_kwh, |c| c.cents_per_kwh)
    }

    pub fn sign_fixed_power_contract(&mut self) -> Result<(), Error> {
        if self.insolvent() {
            return Err(Error::Insolvent);
        }
        if self.power_contract.is_some() {
            return Err(Error::ContractActive);
        }
        self.power_contract = Some(PowerContract {
            cents_per_kwh: self.region.tariff(FIXED_TARIFF_CENTS),
            days_remaining: FIXED_TERM_DAYS,
        });
        Ok(())
    }

    pub fn agent_slots(&self) -> u8 {
        self.agent_slots
    }

    pub fn set_agent_slots(&mut self, slots: u8) -> Result<(), Error> {
        if self.insolvent() {
            return Err(Error::Insolvent);
        }
        if slots > MAX_AGENT_SLOTS {
            return Err(Error::AgentLimitExceeded);
        }
        self.agent_slots = slots;
        Ok(())
    }

    pub fn coins(&self) -> i64 {
        self.coins
    }

    fn buy_coins(&mut self, count: i64, price: i64) -> Result<(), Error> {
        if self.insolvent() {
            return Err(Error::Insolvent);
        }
        if count < 0 {
            return Err(Error::NegativeAmount);
        }
        let cost = mul(count, price)?;
        if cost > self.accounts.cash {
            return Err(Error::InsufficientCash);
        }
        let mut updated = self.clone();
        updated.coins = add(updated.coins, count)?;
        updated.accounts.coin_book = add(updated.accounts.coin_book, cost)?;
        updated.accounts.cash -= cost;
        *self = updated;
        Ok(())
    }

    fn sell_coins(&mut self, count: i64, price: i64) -> Result<i64, Error> {
        if self.insolvent() {
            return Err(Error::Insolvent);
        }
        if count < 0 {
            return Err(Error::NegativeAmount);
        }
        if count > self.coins {
            return Err(Error::InsufficientInventory);
        }
        if count == 0 {
            return Ok(0);
        }
        // Weighted-average cost, with the final sale clearing rounding residue.
        let basis = (i128::from(self.accounts.coin_book) * i128::from(count)
            / i128::from(self.coins)) as i64;
        let proceeds = mul(count, price)?;
        let mut updated = self.clone();
        updated.coins -= count;
        updated.accounts.coin_book -= basis;
        updated.accounts.cash = add(updated.accounts.cash, proceeds)?;
        if proceeds >= basis {
            updated.accounts.revenue = add(updated.accounts.revenue, proceeds - basis)?;
        } else {
            updated.accounts.expense = add(updated.accounts.expense, basis - proceeds)?;
        }
        *self = updated;
        Ok(proceeds)
    }

    /// Credit ceiling: half of initial equity, with a maximum of $25,000.
    pub fn credit_limit(&self) -> i64 {
        (self.accounts.opening_equity / 2).min(2_500_000)
    }

    pub fn borrow(&mut self, cents: i64) -> Result<(), Error> {
        if self.insolvent() {
            return Err(Error::Insolvent);
        }
        if cents < 0 {
            return Err(Error::NegativeAmount);
        }
        if cents > self.credit_limit() - self.accounts.debt {
            return Err(Error::CreditLimitExceeded);
        }
        let cash = add(self.accounts.cash, cents)?;
        self.accounts.cash = cash;
        self.accounts.debt += cents;
        Ok(())
    }

    pub fn repay(&mut self, cents: i64) -> Result<(), Error> {
        if self.insolvent() {
            return Err(Error::Insolvent);
        }
        if cents < 0 {
            return Err(Error::NegativeAmount);
        }
        if cents > self.accounts.debt {
            return Err(Error::RepaymentExceedsDebt);
        }
        if cents > self.accounts.cash {
            return Err(Error::InsufficientCash);
        }
        self.accounts.cash -= cents;
        self.accounts.debt -= cents;
        Ok(())
    }

    pub fn accounts(&self) -> Accounts {
        self.accounts
    }

    pub fn insolvent(&self) -> bool {
        self.accounts.payable > 0
    }

    pub fn capacity(&self) -> Result<i64, Error> {
        let mut total = 0;
        for (tier, count) in [Hardware::Entry, Hardware::Balanced, Hardware::Efficient]
            .into_iter()
            .zip(self.hardware)
        {
            total = add(total, mul(tier.capacity(), count)?)?;
        }
        Ok(total)
    }

    pub fn purchase_price(&self, tier: Hardware) -> i64 {
        if tier == Hardware::Entry {
            tier.cost() * self.entry_price_percent / 100
        } else {
            tier.cost()
        }
    }

    pub fn buy(&mut self, tier: Hardware, count: i64) -> Result<(), Error> {
        if self.insolvent() {
            return Err(Error::Insolvent);
        }
        if count < 0 {
            return Err(Error::NegativeAmount);
        }
        let unit_price = self.purchase_price(tier);
        let cost = mul(unit_price, count)?;
        if cost > self.accounts.cash {
            return Err(Error::InsufficientCash);
        }
        let mut updated = self.clone();
        let index = tier as usize;
        updated.hardware[index] = add(updated.hardware[index], count)?;
        updated.accounts.equipment = add(updated.accounts.equipment, cost)?;
        updated.accounts.cash -= cost;
        updated.capacity()?;
        if updated.installed_watts()? > updated.region.grid_limit_watts() {
            return Err(Error::GridCapacityExceeded);
        }
        // Grid limits bound the allocation to at most 400 individual assets.
        for _ in 0..count {
            updated.assets.push(Asset::new(tier, unit_price));
        }
        *self = updated;
        Ok(())
    }

    pub fn inventory(&self, tier: Hardware) -> Inventory {
        let mut inventory = Inventory {
            count: 0,
            book_cents: 0,
            resale_cents: 0,
            oldest_days: 0,
        };
        for asset in self.assets.iter().filter(|asset| asset.tier == tier) {
            inventory.count += 1;
            inventory.book_cents += asset.book_cents;
            inventory.resale_cents += asset.resale_cents();
            inventory.oldest_days = inventory.oldest_days.max(asset.wear);
        }
        inventory
    }

    /// Sell oldest assets first. Cash proceeds are separate from operating
    /// revenue; the discount to carrying value is recognized as a loss.
    pub fn sell(&mut self, tier: Hardware, count: i64) -> Result<SaleReport, Error> {
        if self.insolvent() {
            return Err(Error::Insolvent);
        }
        if count < 0 {
            return Err(Error::NegativeAmount);
        }
        if count > self.hardware[tier as usize] {
            return Err(Error::InsufficientInventory);
        }
        let mut updated = self.clone();
        let mut remaining = count;
        let mut book = 0;
        let mut proceeds = 0;
        updated.assets.retain(|asset| {
            if asset.tier == tier && remaining > 0 {
                remaining -= 1;
                book += asset.book_cents;
                proceeds += asset.resale_cents();
                false
            } else {
                true
            }
        });
        let loss = book - proceeds;
        updated.hardware[tier as usize] -= count;
        updated.accounts.equipment -= book;
        updated.accounts.cash = add(updated.accounts.cash, proceeds)?;
        updated.accounts.expense = add(updated.accounts.expense, loss)?;
        *self = updated;
        Ok(SaleReport {
            count,
            proceeds,
            book_removed: book,
            loss,
        })
    }

    pub fn retains_mining_rewards(&self) -> bool {
        self.retain_mining_rewards
    }

    pub fn allocate(&mut self, mining_percent: u8) -> Result<(), Error> {
        if self.insolvent() {
            return Err(Error::Insolvent);
        }
        if mining_percent > 100 {
            return Err(Error::InvalidAllocation);
        }
        self.mining_percent = mining_percent;
        Ok(())
    }

    pub fn advance(&mut self) -> Result<DailyReport, Error> {
        self.advance_with_mining_reward(None)
    }

    fn advance_with_mining_reward(
        &mut self,
        reward_units: Option<i64>,
    ) -> Result<DailyReport, Error> {
        if self.insolvent() {
            return Err(Error::Insolvent);
        }
        let capacity = self.capacity()?;
        let mining = mul(capacity, i64::from(self.mining_percent))? / 100;
        let inference = (capacity - mining).min(self.market.inference_demand);
        let watts = self.installed_watts()?;
        // Full load for useful work, 20% baseline for idle capacity.
        let used = add(mining, inference)?;
        let active_watts = if capacity == 0 {
            0
        } else {
            let idle = watts / 5;
            add(idle, mul(watts - idle, used)? / capacity)?
        };
        let tariff = self.effective_power_tariff();
        let energy_wh = mul(active_watts, 24)?;
        let energy_numerator = mul(energy_wh, tariff)?;
        let energy = add(energy_numerator, 999)? / 1000;
        let reward = reward_units.unwrap_or(mining);
        let mining_revenue = mul(reward, self.market.mining_cents_per_unit)?;
        let coins_retained = if self.retain_mining_rewards {
            reward
        } else {
            0
        };
        let retained_value = mul(coins_retained, self.market.mining_cents_per_unit)?;
        let inference_revenue = mul(inference, self.market.inference_cents_per_unit)?;
        // Each slot can enhance one fulfilled inference job. Failures still
        // deliver the underlying inference service, but earn no agent premium.
        let agent_jobs = inference.min(i64::from(self.agent_slots));
        let mut agent_rng = self.rng ^ 0xa431_37c9_3f85_d2e1;
        let agent_successes = (0..agent_jobs)
            .filter(|_| next_random(&mut agent_rng) % 100 < AGENT_RELIABILITY_PERCENT)
            .count() as i64;
        let agent_revenue = mul(agent_successes, AGENT_SUCCESS_PREMIUM)?;
        let agent_cost = mul(i64::from(self.agent_slots), AGENT_SLOT_COST)?;
        let revenue = add(add(mining_revenue, inference_revenue)?, agent_revenue)?;
        // Five basis points per day, rounded up to the nearest cent.
        let interest_cost = (self.accounts.debt + 1_999) / 2_000;
        let operating_bill = add(add(energy, agent_cost)?, interest_cost)?;
        let mut updated = self.clone();
        updated.day = updated.day.checked_add(1).ok_or(Error::Overflow)?;
        updated.accounts.revenue = add(updated.accounts.revenue, revenue)?;
        updated.coins = add(updated.coins, coins_retained)?;
        updated.accounts.coin_book = add(updated.accounts.coin_book, retained_value)?;
        let depreciation = updated.assets.iter_mut().map(Asset::age).sum::<i64>();
        updated.accounts.equipment -= depreciation;
        updated.accounts.expense =
            add(add(updated.accounts.expense, operating_bill)?, depreciation)?;
        let available = add(updated.accounts.cash, revenue - retained_value)?;
        let payment = available.min(operating_bill);
        updated.accounts.cash = available - payment;
        updated.accounts.payable = operating_bill - payment;
        let report = DailyReport {
            day: updated.day,
            market: self.market,
            mining_units: mining,
            inference_units: inference,
            mining_revenue,
            coins_retained,
            inference_revenue,
            agent_jobs,
            agent_successes,
            agent_revenue,
            agent_cost,
            interest_cost,
            energy_cost: energy,
            energy_wh,
            depreciation,
            effective_power_cents_per_kwh: tariff,
            cash: updated.accounts.cash,
            unpaid: updated.accounts.payable,
        };
        if let Some(contract) = &mut updated.power_contract {
            contract.days_remaining -= 1;
            if contract.days_remaining == 0 {
                updated.power_contract = None;
            }
        }
        updated.market = next_market(&mut updated.rng);
        updated.market.power_cents_per_kwh =
            updated.region.tariff(updated.market.power_cents_per_kwh);
        *self = updated;
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equipment_is_capital_not_expense() {
        let mut firm = Business::new(200_000, 42).unwrap();
        firm.buy(Hardware::Balanced, 1).unwrap();
        assert_eq!(firm.accounts().cash(), 80_000);
        assert_eq!(firm.accounts().equipment(), 120_000);
        assert_eq!(firm.accounts().profit(), 0);
        assert!(firm.accounts().balanced());
    }

    #[test]
    fn replay_and_accounting_across_seeds() {
        for seed in 0..100 {
            let mut a = Business::new(1_000_000, seed).unwrap();
            a.buy(Hardware::Balanced, 2).unwrap();
            let mut b = a.clone();
            for day in 0..365 {
                let allocation = (day % 101) as u8;
                a.allocate(allocation).unwrap();
                b.allocate(allocation).unwrap();
                assert_eq!(a.advance(), b.advance());
                assert_eq!(a, b);
                assert!(a.accounts().balanced());
                if a.insolvent() {
                    break;
                }
            }
        }
    }

    #[test]
    fn demand_and_allocation_change_revenue() {
        let mut a = Business::new(300_000, 0).unwrap();
        a.buy(Hardware::Efficient, 1).unwrap();
        a.market = Market {
            power_cents_per_kwh: 10,
            mining_cents_per_unit: 5,
            inference_cents_per_unit: 20,
            inference_demand: 20,
        };
        let mut b = a.clone();
        a.allocate(100).unwrap();
        b.allocate(0).unwrap();
        let x = a.advance().unwrap();
        let y = b.advance().unwrap();
        assert_eq!(x.mining_revenue, 300);
        assert_eq!(y.inference_revenue, 400);
        assert!(y.energy_cost < x.energy_cost);
    }

    #[test]
    fn unpaid_bill_ends_run_without_breaking_balance() {
        let mut firm = Business::new(50_000, 1).unwrap();
        firm.buy(Hardware::Entry, 1).unwrap();
        firm.market = Market {
            power_cents_per_kwh: 40,
            mining_cents_per_unit: 3,
            inference_cents_per_unit: 8,
            inference_demand: 0,
        };
        firm.allocate(100).unwrap();
        let report = firm.advance().unwrap();
        assert_eq!(report.unpaid, 210);
        assert!(firm.insolvent());
        assert!(firm.accounts().balanced());
        let prior = firm.clone();
        assert_eq!(firm.advance(), Err(Error::Insolvent));
        assert_eq!(firm, prior);
    }

    #[test]
    fn fixed_tariff_hedges_spot_prices_without_changing_market_replay() {
        let mut spot = Business::new(1_000_000, 42).unwrap();
        spot.buy(Hardware::Balanced, 2).unwrap();
        spot.allocate(100).unwrap();
        let mut fixed = spot.clone();
        fixed.sign_fixed_power_contract().unwrap();
        let prior = fixed.clone();
        assert_eq!(
            fixed.sign_fixed_power_contract(),
            Err(Error::ContractActive)
        );
        assert_eq!(fixed, prior);
        for day in 1..=30 {
            let a = spot.advance().unwrap();
            let b = fixed.advance().unwrap();
            assert_eq!(a.market, b.market);
            assert_eq!(a.mining_revenue, b.mining_revenue);
            assert_eq!(b.effective_power_cents_per_kwh, FIXED_TARIFF_CENTS);
            assert_eq!(b.energy_cost, 519);
            assert!(fixed.accounts().balanced());
            let remaining = if day == 30 { None } else { Some(30 - day) };
            assert_eq!(fixed.power_contract().map(|c| c.days_remaining), remaining);
        }
        let a = spot.advance().unwrap();
        let b = fixed.advance().unwrap();
        assert_eq!(a.energy_cost, b.energy_cost);
        fixed.sign_fixed_power_contract().unwrap();
    }

    #[test]
    fn fixed_tariff_can_help_or_hurt_and_empty_days_count() {
        let mut spot = Business::new(1_000_000, 0).unwrap();
        spot.buy(Hardware::Entry, 1).unwrap();
        spot.allocate(100).unwrap();
        for tariff in [5, 40] {
            let mut fixed = spot.clone();
            fixed.market.power_cents_per_kwh = tariff;
            fixed.sign_fixed_power_contract().unwrap();
            let mut variable = spot.clone();
            variable.market.power_cents_per_kwh = tariff;
            let a = variable.advance().unwrap();
            let b = fixed.advance().unwrap();
            assert_eq!(a.energy_cost, 6 * tariff);
            assert_eq!(b.energy_cost, 144);
            assert!(variable.accounts().balanced());
            assert!(fixed.accounts().balanced());
        }
        let mut empty = Business::new(0, 2).unwrap();
        empty.sign_fixed_power_contract().unwrap();
        let report = empty.advance().unwrap();
        assert_eq!(report.energy_cost, 0);
        assert_eq!(empty.power_contract().unwrap().days_remaining, 29);
    }

    #[test]
    fn regional_tariffs_preserve_common_benchmark_and_other_quotes() {
        let mut low = Business::new_in_region(1_000_000, 42, PowerRegion::LowCost).unwrap();
        let mut normal = Business::new(1_000_000, 42).unwrap();
        let mut high = Business::new_in_region(1_000_000, 42, PowerRegion::HighCapacity).unwrap();
        for firm in [&mut low, &mut normal, &mut high] {
            firm.buy(Hardware::Balanced, 2).unwrap();
            firm.allocate(100).unwrap();
        }
        for _ in 0..60 {
            let a = low.advance().unwrap();
            let b = normal.advance().unwrap();
            let c = high.advance().unwrap();
            assert_eq!(
                a.market.power_cents_per_kwh,
                b.market.power_cents_per_kwh - 4
            );
            assert_eq!(
                c.market.power_cents_per_kwh,
                b.market.power_cents_per_kwh + 6
            );
            assert_eq!(a.energy_wh, 21_600);
            assert_eq!(a.energy_wh, b.energy_wh);
            assert_eq!(b.energy_wh, c.energy_wh);
            assert_eq!(a.mining_revenue, b.mining_revenue);
            assert_eq!(b.mining_revenue, c.mining_revenue);
            assert_eq!(a.market.inference_demand, c.market.inference_demand);
            assert!(a.energy_cost < b.energy_cost && b.energy_cost < c.energy_cost);
        }
        for firm in [&low, &normal, &high] {
            assert!(firm.accounts().balanced());
        }
    }

    #[test]
    fn grid_limit_rejects_purchase_atomically_and_varies_by_region() {
        let mut low = Business::new_in_region(10_000_000, 1, PowerRegion::LowCost).unwrap();
        low.buy(Hardware::Entry, 20).unwrap();
        assert_eq!(low.installed_watts().unwrap(), 5_000);
        let before = low.clone();
        assert_eq!(
            low.buy(Hardware::Entry, 1),
            Err(Error::GridCapacityExceeded)
        );
        assert_eq!(low, before);
        let mut high = Business::new_in_region(10_000_000, 1, PowerRegion::HighCapacity).unwrap();
        high.buy(Hardware::Entry, 21).unwrap();
        assert_eq!(high.installed_watts().unwrap(), 5_250);
        low.sign_fixed_power_contract().unwrap();
        high.sign_fixed_power_contract().unwrap();
        assert_eq!(low.effective_power_tariff(), 20);
        assert_eq!(high.effective_power_tariff(), 30);
        assert!(low.accounts().balanced());
        assert!(high.accounts().balanced());
    }

    #[test]
    fn depreciation_is_noncash_and_resale_is_fifo() {
        let mut firm = Business::new(1_000_000, 42).unwrap();
        firm.buy(Hardware::Balanced, 1).unwrap();
        let before = firm.accounts();
        let report = firm.advance().unwrap();
        assert_eq!(report.depreciation, 133);
        assert_eq!(firm.accounts().equipment(), 119_867);
        assert_eq!(
            report.cash,
            before.cash() + report.mining_revenue + report.inference_revenue - report.energy_cost
        );
        firm.buy(Hardware::Balanced, 1).unwrap();
        assert_eq!(firm.inventory(Hardware::Balanced).oldest_days, 1);
        let sale = firm.sell(Hardware::Balanced, 1).unwrap();
        assert_eq!(sale.book_removed, 119_867);
        assert_eq!(sale.proceeds, 101_886);
        assert_eq!(sale.loss, 17_981);
        assert_eq!(firm.inventory(Hardware::Balanced).book_cents, 120_000);
        assert_eq!(firm.inventory(Hardware::Balanced).oldest_days, 0);
        assert_eq!(firm.capacity().unwrap(), 30);
        assert_eq!(firm.installed_watts().unwrap(), 450);
        assert!(firm.accounts().balanced());
    }

    #[test]
    fn resale_rejects_invalid_inventory_and_cannot_create_value() {
        let mut firm = Business::new(1_000_000, 1).unwrap();
        firm.buy(Hardware::Entry, 2).unwrap();
        let before = firm.clone();
        assert_eq!(
            firm.sell(Hardware::Entry, 3),
            Err(Error::InsufficientInventory)
        );
        assert_eq!(firm.sell(Hardware::Entry, -1), Err(Error::NegativeAmount));
        assert_eq!(firm, before);
        let sale = firm.sell(Hardware::Entry, 2).unwrap();
        assert_eq!(sale.proceeds, 85_000);
        assert_eq!(firm.accounts().cash(), 985_000);
        assert_eq!(firm.accounts().equipment(), 0);
        assert_eq!(firm.accounts().profit(), -15_000);
        assert_eq!(firm.capacity().unwrap(), 0);
        assert!(firm.accounts().balanced());
    }

    #[test]
    fn wear_floor_and_inventory_accounting_across_long_run() {
        let mut firm = Business::new(10_000_000, 5).unwrap();
        firm.buy(Hardware::Efficient, 2).unwrap();
        for _ in 0..1_000 {
            firm.advance().unwrap();
            assert_eq!(
                firm.inventory(Hardware::Efficient).book_cents,
                firm.accounts().equipment()
            );
            assert!(firm.accounts().balanced());
        }
        let inventory = firm.inventory(Hardware::Efficient);
        assert_eq!(inventory.book_cents, 96_000);
        assert_eq!(inventory.oldest_days, 1_000);
        assert_eq!(firm.advance().unwrap().depreciation, 0);
        firm.sell(Hardware::Efficient, 2).unwrap();
        assert_eq!(firm.accounts().equipment(), 0);
        assert!(firm.accounts().balanced());
    }

    #[test]
    fn agent_service_is_bounded_and_replayable() {
        let mut base = Business::new(1_000_000, 42).unwrap();
        base.buy(Hardware::Balanced, 1).unwrap();
        base.allocate(0).unwrap();
        let mut enhanced = base.clone();
        enhanced.set_agent_slots(10).unwrap();
        let mut successes = 0;
        let mut failures = 0;
        for _ in 0..40 {
            let a = base.advance().unwrap();
            let b = enhanced.advance().unwrap();
            assert_eq!(a.market, b.market);
            assert_eq!(a.inference_units, b.inference_units);
            assert_eq!(a.energy_cost, b.energy_cost);
            assert_eq!(b.agent_jobs, 10);
            assert!(b.agent_successes <= b.agent_jobs);
            assert_eq!(b.agent_cost, 50);
            assert_eq!(b.agent_revenue, b.agent_successes * 12);
            successes += b.agent_successes;
            failures += b.agent_jobs - b.agent_successes;
            assert!(enhanced.accounts().balanced());
        }
        assert!(successes > 0 && failures > 0);
        let mut replay = enhanced.clone();
        assert_eq!(enhanced.advance(), replay.advance());
        assert_eq!(enhanced, replay);
    }

    #[test]
    fn idle_agents_cost_cash_and_limits_are_atomic() {
        let mut firm = Business::new(100, 42).unwrap();
        firm.set_agent_slots(10).unwrap();
        let before = firm.clone();
        assert_eq!(
            firm.set_agent_slots(MAX_AGENT_SLOTS + 1),
            Err(Error::AgentLimitExceeded)
        );
        assert_eq!(firm, before);
        let report = firm.advance().unwrap();
        assert_eq!(report.agent_jobs, 0);
        assert_eq!(report.agent_revenue, 0);
        assert_eq!(report.agent_cost, 50);
        assert_eq!(report.cash, 50);
        firm.set_agent_slots(20).unwrap();
        let report = firm.advance().unwrap();
        assert_eq!(report.unpaid, 50);
        assert!(firm.insolvent());
        assert!(firm.accounts().balanced());
    }

    #[test]
    fn borrowing_and_repayment_preserve_equity() {
        let mut firm = Business::new(1_000_000, 42).unwrap();
        assert_eq!(firm.credit_limit(), 500_000);
        firm.borrow(400_000).unwrap();
        assert_eq!(firm.accounts().cash(), 1_400_000);
        assert_eq!(firm.accounts().debt(), 400_000);
        assert_eq!(firm.accounts().profit(), 0);
        let before = firm.clone();
        assert_eq!(firm.borrow(100_001), Err(Error::CreditLimitExceeded));
        assert_eq!(firm.repay(400_001), Err(Error::RepaymentExceedsDebt));
        assert_eq!(firm, before);
        let report = firm.advance().unwrap();
        assert_eq!(report.interest_cost, 200);
        assert_eq!(firm.accounts().profit(), -200);
        firm.repay(400_000).unwrap();
        assert_eq!(firm.accounts().cash(), 999_800);
        assert_eq!(firm.accounts().debt(), 0);
        assert_eq!(firm.advance().unwrap().interest_cost, 0);
        assert!(firm.accounts().balanced());
    }

    #[test]
    fn unpaid_interest_is_a_liability_not_created_cash() {
        let mut firm = Business::new(40_000, 42).unwrap();
        firm.borrow(10_000).unwrap();
        firm.buy(Hardware::Entry, 1).unwrap();
        firm.allocate(100).unwrap();
        firm.market.power_cents_per_kwh = 40;
        firm.market.mining_cents_per_unit = 3;
        let report = firm.advance().unwrap();
        assert_eq!(report.interest_cost, 5);
        assert_eq!(report.unpaid, 215);
        assert_eq!(firm.accounts().debt(), 10_000);
        assert!(firm.insolvent());
        assert!(firm.accounts().balanced());
    }

    #[test]
    fn invalid_commands_leave_state_intact() {
        let mut firm = Business::new(100_000, 1).unwrap();
        let prior = firm.clone();
        assert_eq!(firm.buy(Hardware::Entry, -1), Err(Error::NegativeAmount));
        assert_eq!(firm.buy(Hardware::Entry, i64::MAX), Err(Error::Overflow));
        assert_eq!(
            firm.buy(Hardware::Efficient, 1),
            Err(Error::InsufficientCash)
        );
        assert_eq!(firm.allocate(101), Err(Error::InvalidAllocation));
        assert_eq!(firm, prior);
    }
}
