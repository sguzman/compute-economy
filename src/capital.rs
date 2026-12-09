//! B03: matched capital allocation and risk comparisons.
use crate::economy::shared::{Calibration, INITIAL_EXCHANGE_COINS, World};
use crate::economy::{Hardware, PowerRegion};
use crate::presentation::OperatingPlan;

const SELECTED: Calibration = Calibration {
    inference_price: 160,
    inference_demand: 300,
    entry_price: 60,
    coin_limit: 200,
};
const DAYS: u64 = 365;
const SEEDS: u64 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Policy {
    Static1,
    Static2,
    Static4,
    Static7,
    DebtStatic4,
    ExpandCash,
    ExpandCredit,
    HoldCoins,
    Acquire,
}

impl Policy {
    const ALL: [Self; 9] = [
        Self::Static1,
        Self::Static2,
        Self::Static4,
        Self::Static7,
        Self::DebtStatic4,
        Self::ExpandCash,
        Self::ExpandCredit,
        Self::HoldCoins,
        Self::Acquire,
    ];

    fn start(self, seed: u64, scenario: Scenario) -> World {
        let mut world = World::with_calibration(
            scenario.capital,
            seed,
            scenario.region,
            scenario.calibration,
        )
        .unwrap();
        let count = match self {
            Self::Static2 => 2,
            Self::Static4 | Self::DebtStatic4 => 4,
            Self::Static7 => 7,
            _ => 1,
        };
        world.buy(Hardware::Efficient, count).unwrap();
        if self == Self::DebtStatic4 {
            world.borrow(500_000).unwrap();
        }
        if self == Self::HoldCoins {
            world.retain_mining_rewards(true).unwrap();
        }
        world
    }
}

fn best_plan(world: &World) -> (u8, i128) {
    [0, 50, 100]
        .into_iter()
        .map(|allocation| {
            let plan = OperatingPlan::estimate(world, allocation).unwrap();
            (allocation, plan.expected_earnings)
        })
        .max_by_key(|&(_, earnings)| earnings)
        .unwrap()
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Totals {
    trials: u64,
    survivors: u64,
    profitable: u64,
    net: i128,
    market_adjusted_net: i128,
    cash: i128,
    minimum_cash: i128,
    drawdown: i128,
    capacity: i128,
    interest: i128,
    dividends: i128,
    debt: i128,
    peak_debt: i128,
    acquisitions: u64,
    expansion: u64,
    days: u64,
}

#[derive(Debug, Clone, Copy)]
struct Scenario {
    region: PowerRegion,
    capital: i64,
    reserve: i64,
    calibration: Calibration,
}

fn trial(policy: Policy, scenario: Scenario, seed: u64, days: u64, t: &mut Totals) {
    let Scenario {
        region,
        capital,
        reserve,
        calibration,
    } = scenario;
    let mut world = policy.start(seed, scenario);
    let mut recent = std::collections::VecDeque::new();
    let mut minimum_cash = world.firms()[0].accounts().cash();
    let mut peak_equity = i128::from(capital);
    let mut max_drawdown = 0;
    let mut peak_debt = world.firms()[0].accounts().debt();
    let mut issued = 0;
    for day in 0..days {
        if policy == Policy::HoldCoins && day > 0 && day.is_multiple_of(30) {
            let coins = world.firms()[0].coins();
            world.sell_coins(coins).unwrap();
        }
        if policy == Policy::Acquire && !world.owns(2) && day.is_multiple_of(30) {
            let price = world.valuation(2).unwrap();
            if !world.firms()[2].insolvent()
                && world.firms()[0].accounts().cash() >= price + reserve
            {
                world.acquire(2).unwrap();
                t.acquisitions += 1;
            }
        }
        if matches!(policy, Policy::ExpandCash | Policy::ExpandCredit)
            && day > 0
            && day.is_multiple_of(14)
            && recent.iter().sum::<i128>() > 0
        {
            let (_, prior) = best_plan(&world);
            let firm = &world.firms()[0];
            let cost = Hardware::Efficient.cost();
            let cash = firm.accounts().cash();
            let gap = (reserve + cost - cash).max(0);
            let credit = firm.credit_limit() - firm.accounts().debt();
            let fits = firm.installed_watts().unwrap() + Hardware::Efficient.watts()
                <= region.grid_limit_watts();
            if fits
                && firm.capacity().unwrap() < 420
                && (gap == 0 || (policy == Policy::ExpandCredit && gap <= credit))
            {
                let mut candidate = world.clone();
                if gap > 0 {
                    candidate.borrow(gap).unwrap();
                }
                candidate.buy(Hardware::Efficient, 1).unwrap();
                let (_, next) = best_plan(&candidate);
                if next > prior && next > 0 {
                    world = candidate;
                    t.expansion += 1;
                }
            }
        }
        if policy == Policy::ExpandCredit && day > 0 && day.is_multiple_of(30) {
            let a = world.firms()[0].accounts();
            let payment = (a.cash() - reserve).max(0).min(a.debt()).min(50_000);
            world.repay(payment).unwrap();
        }
        let (allocation, _) = best_plan(&world);
        world.allocate(allocation).unwrap();
        let a = world.firms()[0].accounts();
        minimum_cash = minimum_cash.min(a.cash());
        peak_debt = peak_debt.max(a.debt());
        let report = world.advance().unwrap();
        let r = report.settlements[0].unwrap();
        let revenue = i128::from(r.mining_revenue)
            + i128::from(r.inference_revenue)
            + i128::from(r.agent_revenue);
        let costs = i128::from(r.energy_cost)
            + i128::from(r.agent_cost)
            + i128::from(r.depreciation)
            + i128::from(r.interest_cost);
        recent.push_back(revenue - costs);
        if recent.len() > 14 {
            recent.pop_front();
        }
        issued += report.coins_issued;
        assert!(report.coins_issued <= calibration.coin_limit);
        let held: i64 = world.firms().iter().map(|f| f.coins()).sum();
        assert_eq!(
            world.exchange_coins() + held,
            INITIAL_EXCHANGE_COINS + issued
        );
        for firm in world.firms() {
            assert!(firm.accounts().balanced());
            assert!(firm.accounts().cash() >= 0);
            assert!(firm.installed_watts().unwrap() <= firm.region().grid_limit_watts());
        }
        t.interest += i128::from(r.interest_cost);
        t.dividends += i128::from(report.dividends.iter().sum::<i64>());
        t.days += 1;
        minimum_cash = minimum_cash.min(world.firms()[0].accounts().cash());
        let equity = world.group_net_assets();
        peak_equity = peak_equity.max(equity);
        max_drawdown = max_drawdown.max(peak_equity - equity);
        if world.firms()[0].insolvent() {
            break;
        }
    }
    let net = world.group_net_assets() - i128::from(capital);
    let firm = &world.firms()[0];
    let a = firm.accounts();
    // Market-adjust only parent coin holdings; all other assets stay at book.
    let coin_adjustment = i128::from(firm.coins())
        * i128::from(world.benchmark().mining_cents_per_unit)
        - i128::from(a.coin_book());
    t.trials += 1;
    t.survivors += u64::from(!firm.insolvent());
    t.profitable += u64::from(net > 0);
    t.net += net;
    t.market_adjusted_net += net + coin_adjustment;
    t.cash += i128::from(a.cash());
    t.minimum_cash += i128::from(minimum_cash);
    t.drawdown += max_drawdown;
    t.capacity += i128::from(firm.capacity().unwrap());
    t.debt += i128::from(a.debt());
    t.peak_debt += i128::from(peak_debt);
}

pub fn report() {
    println!("C05_CAPITAL_VALIDATION seeds=48..63 days={DAYS}");
    for calibration in [Calibration::BASELINE, SELECTED] {
        for (capital, reserve) in [(2_000_000, 500_000), (400_000, 100_000)] {
            for region in [
                PowerRegion::LowCost,
                PowerRegion::Standard,
                PowerRegion::HighCapacity,
            ] {
                for policy in Policy::ALL {
                    if capital == 400_000
                        && !matches!(
                            policy,
                            Policy::Static1
                                | Policy::ExpandCash
                                | Policy::ExpandCredit
                                | Policy::HoldCoins
                        )
                    {
                        continue;
                    }
                    let scenario = Scenario {
                        region,
                        capital,
                        reserve,
                        calibration,
                    };
                    let mut t = Totals::default();
                    for seed in 48..48 + SEEDS {
                        trial(policy, scenario, seed, DAYS, &mut t);
                    }
                    println!(
                        "C05_CAP_VALID price={} demand={} limit={} capital={capital} {region:?} {policy:?} trials={} survivors={} profitable={} days={} net={} adjusted_net={} cash={} minimum_cash={} drawdown={} capacity={} interest={} dividends={} debt={} peak_debt={} acquisitions={} expansions={}",
                        calibration.inference_price,
                        calibration.inference_demand,
                        calibration.coin_limit,
                        t.trials,
                        t.survivors,
                        t.profitable,
                        t.days,
                        t.net,
                        t.market_adjusted_net,
                        t.cash,
                        t.minimum_cash,
                        t.drawdown,
                        t.capacity,
                        t.interest,
                        t.dividends,
                        t.debt,
                        t.peak_debt,
                        t.acquisitions,
                        t.expansion
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capital_policies_are_reproducible() {
        for policy in Policy::ALL {
            let mut a = Totals::default();
            let mut b = Totals::default();
            let scenario = Scenario {
                region: PowerRegion::LowCost,
                capital: 2_000_000,
                reserve: 500_000,
                calibration: SELECTED,
            };
            trial(policy, scenario, 42, 60, &mut a);
            trial(policy, scenario, 42, 60, &mut b);
            assert_eq!(a, b);
        }
    }
}
