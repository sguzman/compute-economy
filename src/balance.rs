//! Controlled C05 operating economics experiment. All money in cents.
use crate::economy::shared::{Calibration, World};
use crate::economy::{Hardware, PowerRegion};
use crate::presentation::OperatingPlan;

const CAPITAL: i64 = 2_000_000;
const SEEDS: u64 = 16;
const DAYS: u64 = 180;

#[derive(Debug, Clone, Copy)]
enum Allocation {
    Mining,
    Inference,
    Split,
    Forecast,
}

#[derive(Debug, Clone, Copy)]
struct Case {
    region: PowerRegion,
    tier: Hardware,
    allocation: Allocation,
    agents: u8,
    fixed: bool,
    capacity: i64,
    calibration: Calibration,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Totals {
    trials: u64,
    survivors: u64,
    profitable: u64,
    days: u64,
    positive_days: u64,
    mining: i128,
    inference: i128,
    agent_revenue: i128,
    energy: i128,
    agent_cost: i128,
    depreciation: i128,
    net: i128,
    cash: i128,
    jobs: i128,
    requested: i128,
    coins: i128,
    work: i128,
    min_profit: Option<i128>,
    max_profit: Option<i128>,
}

impl Case {
    fn start(self, seed: u64) -> World {
        let mut world =
            World::with_calibration(CAPITAL, seed, self.region, self.calibration).unwrap();
        world
            .buy(self.tier, self.capacity / self.tier.capacity())
            .unwrap();
        world.set_agent_slots(self.agents).unwrap();
        world
    }

    fn decide(self, world: &mut World) {
        if self.fixed && world.firms()[0].power_contract().is_none() {
            world.sign_fixed_power_contract().unwrap();
        }
        let allocation = match self.allocation {
            Allocation::Mining => 100,
            Allocation::Inference => 0,
            Allocation::Split => 50,
            Allocation::Forecast => [0, 50, 100]
                .into_iter()
                .max_by_key(|&p| OperatingPlan::estimate(world, p).unwrap().expected_earnings)
                .unwrap(),
        };
        world.allocate(allocation).unwrap();
    }

    fn trial(self, seed: u64, horizon: u64, totals: &mut Totals) {
        let mut world = self.start(seed);
        let mut profit = 0_i128;
        for _ in 0..horizon {
            self.decide(&mut world);
            let report = world.advance().unwrap();
            let r = report.settlements[0].unwrap();
            let revenue = i128::from(r.mining_revenue)
                + i128::from(r.inference_revenue)
                + i128::from(r.agent_revenue);
            let costs =
                i128::from(r.energy_cost) + i128::from(r.agent_cost) + i128::from(r.depreciation);
            let margin = revenue - costs;
            profit += margin;
            totals.days += 1;
            totals.positive_days += u64::from(margin > 0);
            totals.mining += i128::from(r.mining_revenue);
            totals.inference += i128::from(r.inference_revenue);
            totals.agent_revenue += i128::from(r.agent_revenue);
            totals.energy += i128::from(r.energy_cost);
            totals.agent_cost += i128::from(r.agent_cost);
            totals.depreciation += i128::from(r.depreciation);
            totals.jobs += i128::from(r.inference_units);
            totals.requested += i128::from(self.capacity - r.mining_units);
            totals.coins += i128::from(report.coin_rewards[0]);
            totals.work += i128::from(r.mining_units);
            assert_eq!(r.interest_cost, 0);
            assert_eq!(
                report.coins_issued,
                report.mining_work.min(self.calibration.coin_limit)
            );
            assert_eq!(
                report.inference_served,
                report
                    .inference_requested
                    .min(report.benchmark.inference_demand)
            );
            assert_eq!(world.firms()[0].accounts().profit(), profit);
            assert_eq!(world.group_net_assets(), i128::from(CAPITAL) + profit);
            assert!(world.firms().iter().all(|f| f.accounts().balanced()));
            if world.firms()[0].insolvent() {
                break;
            }
        }
        totals.trials += 1;
        totals.survivors += u64::from(!world.firms()[0].insolvent());
        totals.profitable += u64::from(profit > 0);
        totals.net += profit;
        totals.cash += i128::from(world.firms()[0].accounts().cash());
        totals.min_profit = Some(totals.min_profit.map_or(profit, |v| v.min(profit)));
        totals.max_profit = Some(totals.max_profit.map_or(profit, |v| v.max(profit)));
    }
}

fn cases() -> Vec<Case> {
    let mut result = Vec::new();
    for region in [
        PowerRegion::LowCost,
        PowerRegion::Standard,
        PowerRegion::HighCapacity,
    ] {
        for tier in [Hardware::Entry, Hardware::Balanced, Hardware::Efficient] {
            for allocation in [
                Allocation::Mining,
                Allocation::Inference,
                Allocation::Split,
                Allocation::Forecast,
            ] {
                for agents in [0, 10] {
                    for fixed in [false, true] {
                        result.push(Case {
                            region,
                            tier,
                            allocation,
                            agents,
                            fixed,
                            capacity: 60,
                            calibration: Calibration::BASELINE,
                        });
                    }
                }
            }
        }
    }
    result
}

/// Emit integer sums rather than rounded means so matched factor contrasts
/// and profitability distributions can be audited from CI logs.
pub fn report() {
    baseline_report();
    calibration_report();
    depth_report();
    holdout_report();
}

fn baseline_report() {
    println!("C05_DESIGN seeds={SEEDS} days={DAYS} capital={CAPITAL} capacity=60");
    for case in cases() {
        let mut t = Totals::default();
        for seed in 0..SEEDS {
            case.trial(seed, DAYS, &mut t);
        }
        assert_eq!(
            t.net,
            t.mining + t.inference + t.agent_revenue - t.energy - t.agent_cost - t.depreciation
        );
        println!(
            "C05_FACTOR {:?} {:?} {:?} agents={} fixed={} trials={} survivors={} profitable={} days={} positive_days={} net={} cash={} mining={} inference={} agent_revenue={} energy={} agent_cost={} depreciation={} jobs={} requested={} coins={} work={} min={} max={}",
            case.region,
            case.tier,
            case.allocation,
            case.agents,
            case.fixed,
            t.trials,
            t.survivors,
            t.profitable,
            t.days,
            t.positive_days,
            t.net,
            t.cash,
            t.mining,
            t.inference,
            t.agent_revenue,
            t.energy,
            t.agent_cost,
            t.depreciation,
            t.jobs,
            t.requested,
            t.coins,
            t.work,
            t.min_profit.unwrap(),
            t.max_profit.unwrap()
        );
    }
}

// Training subset, matched against the exact same seed/strategy cells.
fn calibration_report() {
    println!("C05_CALIBRATION seeds=8 days={DAYS} capacity=60");
    for price in [100, 135, 160] {
        for demand in [100, 150] {
            for entry in [100, 60] {
                let calibration = Calibration {
                    inference_price: price,
                    inference_demand: demand,
                    entry_price: entry,
                    coin_limit: 100,
                };
                for mut case in cases().into_iter().filter(|case| {
                    !case.fixed
                        && case.region != PowerRegion::HighCapacity
                        && !matches!(case.allocation, Allocation::Split)
                }) {
                    case.calibration = calibration;
                    let mut t = Totals::default();
                    for seed in 0..8 {
                        case.trial(seed, DAYS, &mut t);
                    }
                    println!(
                        "C05_CAL price={price} demand={demand} entry={entry} {:?} {:?} {:?} agents={} trials={} survivors={} profitable={} net={} min={} max={} jobs={} requested={} coins={} work={} energy={} depreciation={} mining={} inference={} agent_revenue={} agent_cost={}",
                        case.region,
                        case.tier,
                        case.allocation,
                        case.agents,
                        t.trials,
                        t.survivors,
                        t.profitable,
                        t.net,
                        t.min_profit.unwrap(),
                        t.max_profit.unwrap(),
                        t.jobs,
                        t.requested,
                        t.coins,
                        t.work,
                        t.energy,
                        t.depreciation,
                        t.mining,
                        t.inference,
                        t.agent_revenue,
                        t.agent_cost
                    );
                }
            }
        }
    }
}

// Screen global finite market depth, not player-specific subsidies.
fn depth_report() {
    println!("C05_DEPTH_DESIGN seeds=0..7 days={DAYS}");
    let mut profiles = vec![Calibration::BASELINE];
    for price in [135, 160] {
        for demand in [150, 300, 600] {
            for coin_limit in [100, 200, 400] {
                profiles.push(Calibration {
                    inference_price: price,
                    inference_demand: demand,
                    entry_price: 60,
                    coin_limit,
                });
            }
        }
    }
    for profile in profiles {
        for region in [
            PowerRegion::LowCost,
            PowerRegion::Standard,
            PowerRegion::HighCapacity,
        ] {
            for capacity in [60, 120, 240, 420] {
                for allocation in [
                    Allocation::Mining,
                    Allocation::Inference,
                    Allocation::Forecast,
                ] {
                    let case = Case {
                        region,
                        tier: Hardware::Efficient,
                        allocation,
                        agents: 0,
                        fixed: false,
                        capacity,
                        calibration: profile,
                    };
                    let mut t = Totals::default();
                    for seed in 0..8 {
                        case.trial(seed, DAYS, &mut t);
                    }
                    println!(
                        "C05_DEPTH price={} demand={} entry={} limit={} {region:?} {allocation:?} capacity={capacity} trials={} survivors={} profitable={} net={} min={} max={} days={} positive_days={} jobs={} requested={} coins={} work={}",
                        profile.inference_price,
                        profile.inference_demand,
                        profile.entry_price,
                        profile.coin_limit,
                        t.trials,
                        t.survivors,
                        t.profitable,
                        t.net,
                        t.min_profit.unwrap(),
                        t.max_profit.unwrap(),
                        t.days,
                        t.positive_days,
                        t.jobs,
                        t.requested,
                        t.coins,
                        t.work
                    );
                }
            }
        }
    }
}

// Freeze the shortlist before inspecting the untouched holdout seeds.
fn holdout_report() {
    const HORIZON: u64 = 365;
    println!("C05_HOLDOUT_DESIGN seeds=32..47 days={HORIZON}");
    let profiles = [
        Calibration::BASELINE,
        Calibration {
            inference_price: 135,
            inference_demand: 300,
            entry_price: 60,
            coin_limit: 200,
        },
        Calibration {
            inference_price: 160,
            inference_demand: 300,
            entry_price: 60,
            coin_limit: 200,
        },
        Calibration {
            inference_price: 135,
            inference_demand: 300,
            entry_price: 60,
            coin_limit: 400,
        },
        Calibration {
            inference_price: 135,
            inference_demand: 600,
            entry_price: 60,
            coin_limit: 200,
        },
    ];
    for profile in profiles {
        for mut case in cases() {
            case.calibration = profile;
            holdout_cell(case, HORIZON);
        }
        for region in [
            PowerRegion::LowCost,
            PowerRegion::Standard,
            PowerRegion::HighCapacity,
        ] {
            for capacity in [120, 240, 420] {
                for allocation in [
                    Allocation::Mining,
                    Allocation::Inference,
                    Allocation::Forecast,
                ] {
                    holdout_cell(
                        Case {
                            region,
                            tier: Hardware::Efficient,
                            allocation,
                            agents: 0,
                            fixed: false,
                            capacity,
                            calibration: profile,
                        },
                        HORIZON,
                    );
                }
            }
        }
    }
}

fn holdout_cell(case: Case, horizon: u64) {
    let mut t = Totals::default();
    for seed in 32..48 {
        case.trial(seed, horizon, &mut t);
    }
    let profile = case.calibration;
    println!(
        "C05_HOLD price={} demand={} entry={} limit={} {:?} {:?} {:?} capacity={} agents={} fixed={} trials={} survivors={} profitable={} net={} min={} max={} days={} positive_days={} jobs={} requested={} coins={} work={} mining={} inference={} agent_revenue={} energy={} agent_cost={} depreciation={}",
        profile.inference_price,
        profile.inference_demand,
        profile.entry_price,
        profile.coin_limit,
        case.region,
        case.tier,
        case.allocation,
        case.capacity,
        case.agents,
        case.fixed,
        t.trials,
        t.survivors,
        t.profitable,
        t.net,
        t.min_profit.unwrap(),
        t.max_profit.unwrap(),
        t.days,
        t.positive_days,
        t.jobs,
        t.requested,
        t.coins,
        t.work,
        t.mining,
        t.inference,
        t.agent_revenue,
        t.energy,
        t.agent_cost,
        t.depreciation
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calibration_preserves_accounting_and_baseline() {
        let baseline = World::new(CAPITAL, 42, PowerRegion::LowCost).unwrap();
        let control =
            World::with_calibration(CAPITAL, 42, PowerRegion::LowCost, Calibration::BASELINE)
                .unwrap();
        assert_eq!(baseline, control);
        let mut case = cases()[0];
        case.calibration = Calibration {
            inference_price: 135,
            inference_demand: 150,
            entry_price: 60,
            coin_limit: 200,
        };
        assert_eq!(case.start(42).firms()[0].accounts().equipment(), 180_000);
        let mut totals = Totals::default();
        case.trial(42, 180, &mut totals);
        assert_eq!(totals.days, 180);
        case.capacity = 420;
        case.tier = Hardware::Efficient;
        let mut large = Totals::default();
        case.trial(42, 180, &mut large);
        assert_eq!(large.days, 180);
    }

    #[test]
    fn factorial_design_is_matched_and_reproducible() {
        let cases = cases();
        assert_eq!(cases.len(), 144);
        for case in cases {
            let mut a = Totals::default();
            let mut b = Totals::default();
            assert_eq!(case.start(42).firms()[0].capacity().unwrap(), 60);
            case.trial(42, 31, &mut a);
            case.trial(42, 31, &mut b);
            assert_eq!(a, b);
            assert_eq!(a.days, 31);
        }
    }
}
