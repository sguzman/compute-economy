//! Reproducible integrated economic baseline. All monetary values in cents.
use crate::economy::shared::{DAILY_COIN_LIMIT, FIRM_COUNT, INITIAL_EXCHANGE_COINS, World};
use crate::economy::{Hardware, PowerRegion};

const SEEDS: u64 = 64;
const DAYS: u64 = 365;

#[derive(Clone, Copy, Debug)]
enum Strategy {
    Mining,
    Inference,
    Adaptive,
    Leveraged,
    Consolidation,
}

impl Strategy {
    const ALL: [Self; 5] = [
        Self::Mining,
        Self::Inference,
        Self::Adaptive,
        Self::Leveraged,
        Self::Consolidation,
    ];

    fn start(self, seed: u64) -> World {
        let region = match self {
            Self::Mining => PowerRegion::LowCost,
            Self::Leveraged => PowerRegion::HighCapacity,
            _ => PowerRegion::Standard,
        };
        let mut world = World::new(2_000_000, seed, region).unwrap();
        world.buy(Hardware::Balanced, 2).unwrap();
        match self {
            Self::Leveraged => {
                world.borrow(500_000).unwrap();
                world.buy(Hardware::Efficient, 3).unwrap();
                world.sign_fixed_power_contract().unwrap();
                world.retain_mining_rewards(true).unwrap();
                world.buy_coins(100).unwrap();
            }
            Self::Consolidation => {
                world.acquire(2).unwrap();
                world.set_agent_slots(10).unwrap();
            }
            Self::Inference => world.set_agent_slots(10).unwrap(),
            _ => {}
        }
        world
    }

    fn decide(self, world: &mut World, day: u64) {
        let market = world.benchmark();
        let allocation = match self {
            Self::Mining => 100,
            Self::Inference => 0,
            _ => {
                let mining_quote = market.mining_cents_per_unit * DAILY_COIN_LIMIT
                    / world.previous_mining_work().max(DAILY_COIN_LIMIT);
                if mining_quote >= market.inference_cents_per_unit {
                    100
                } else {
                    0
                }
            }
        };
        world.allocate(allocation).unwrap();
        if matches!(self, Self::Leveraged) && day.is_multiple_of(30) {
            let coins = world.firms()[0].coins();
            world.sell_coins(coins).unwrap();
            let cash = world.firms()[0].accounts().cash();
            let debt = world.firms()[0].accounts().debt();
            let payment = (cash - 200_000).max(0).min(debt).min(50_000);
            world.repay(payment).unwrap();
            if world.firms()[0].power_contract().is_none() {
                world.sign_fixed_power_contract().unwrap();
            }
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Totals {
    survivors: u64,
    profitable: u64,
    days: u64,
    net_assets: i128,
    cash: i128,
    news: u64,
    rival_expansions: u64,
    dividends: i128,
}

fn trial(strategy: Strategy, seed: u64, totals: &mut Totals) {
    let mut world = strategy.start(seed);
    let mut replay = world.clone();
    let mut issued = 0;
    let mut days = 0;
    for day in 0..DAYS {
        strategy.decide(&mut world, day);
        strategy.decide(&mut replay, day);
        let report = world.advance().unwrap();
        assert_eq!(report, replay.advance().unwrap());
        assert_eq!(world, replay);
        issued += report.coins_issued;
        days += 1;
        assert_eq!(
            report.inference_served,
            report
                .inference_requested
                .min(report.benchmark.inference_demand)
        );
        assert_eq!(
            report.coins_issued,
            report.mining_work.min(DAILY_COIN_LIMIT)
        );
        assert_eq!(report.coin_rewards.iter().sum::<i64>(), report.coins_issued);
        let held: i64 = world.firms().iter().map(|firm| firm.coins()).sum();
        assert_eq!(
            world.exchange_coins() + held,
            INITIAL_EXCHANGE_COINS + issued
        );
        for firm in world.firms() {
            let accounts = firm.accounts();
            assert!(accounts.balanced());
            assert!(accounts.cash() >= 0);
            assert!(accounts.equipment() >= 0);
            assert!(accounts.coin_book() >= 0);
            assert!(accounts.debt() >= 0);
            assert!(accounts.payable() >= 0);
            assert!(firm.coins() >= 0);
            assert!(firm.installed_watts().unwrap() <= firm.region().grid_limit_watts());
            let book: i64 = [Hardware::Entry, Hardware::Balanced, Hardware::Efficient]
                .into_iter()
                .map(|tier| {
                    let inventory = firm.inventory(tier);
                    assert!(inventory.count >= 0);
                    inventory.book_cents
                })
                .sum();
            assert_eq!(book, accounts.equipment());
        }
        assert!(world.recent_news().len() <= 64);
        totals.news += report.news.len() as u64;
        totals.rival_expansions += report.rival_expansion.iter().flatten().count() as u64;
        totals.dividends += i128::from(report.dividends.iter().sum::<i64>());
        assert_eq!(report.settlements.len(), FIRM_COUNT);
        if world.firms()[0].insolvent() {
            break;
        }
    }
    let net = world.group_net_assets();
    totals.survivors += u64::from(!world.firms()[0].insolvent());
    totals.profitable += u64::from(net > 2_000_000);
    totals.days += days;
    totals.net_assets += net;
    totals.cash += i128::from(world.firms()[0].accounts().cash());
}

pub fn report() {
    println!("C03_BASELINE seeds={SEEDS} days={DAYS} starting_cents=2000000");
    for strategy in Strategy::ALL {
        let mut totals = Totals::default();
        for seed in 0..SEEDS {
            trial(strategy, seed, &mut totals);
        }
        println!(
            "C03_RESULT {strategy:?} survivors={} profitable={} days={} avg_net={} avg_cash={} news={} expansions={} dividends={}",
            totals.survivors,
            totals.profitable,
            totals.days,
            totals.net_assets / i128::from(SEEDS),
            totals.cash / i128::from(SEEDS),
            totals.news,
            totals.rival_expansions,
            totals.dividends
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integrated_strategy_stress() {
        report();
    }
}
