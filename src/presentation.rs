//! Renderer-independent design tokens and overview presentation.
use crate::Error;
use crate::economy::Business;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Density {
    Comfortable,
    #[default]
    Standard,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub canvas: u32,
    pub panel: u32,
    pub border: u32,
    pub text: u32,
    pub secondary: u32,
    pub accent: u32,
}

impl Theme {
    pub const fn palette(self) -> Palette {
        match self {
            Self::Dark => Palette {
                canvas: 0x0c1017,
                panel: 0x151e2b,
                border: 0x344459,
                text: 0xe6edf5,
                secondary: 0xa7b6c9,
                accent: 0x78a6ff,
            },
            Self::Light => Palette {
                canvas: 0xf4f7fb,
                panel: 0xffffff,
                border: 0xcbd5e1,
                text: 0x142237,
                secondary: 0x52647b,
                accent: 0x2458c6,
            },
        }
    }
}

impl Density {
    pub const fn spacing(self) -> u32 {
        match self {
            Self::Comfortable => 20,
            Self::Standard => 14,
            Self::Compact => 8,
        }
    }

    pub const fn row_height(self) -> u32 {
        match self {
            Self::Comfortable => 48,
            Self::Standard => 40,
            Self::Compact => 32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Preferences {
    pub theme: Theme,
    pub density: Density,
}

/// Presentation-only scale; never changes business economics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FacilityStage {
    Empty,
    Compact,
    Rack,
    Expanded,
}

impl FacilityStage {
    pub const fn from_capacity(capacity: i64) -> Self {
        match capacity {
            ..=0 => Self::Empty,
            1..=29 => Self::Compact,
            30..=119 => Self::Rack,
            _ => Self::Expanded,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Empty => "Empty workspace",
            Self::Compact => "Compact operation",
            Self::Rack => "Rack installation",
            Self::Expanded => "Expanded facility",
        }
    }

    pub const fn asset_key(self) -> &'static str {
        match self {
            Self::Empty => "facility-empty",
            Self::Compact => "facility-compact",
            Self::Rack => "facility-rack",
            Self::Expanded => "facility-expanded",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Overview {
    pub cash: i64,
    pub equipment: i64,
    pub liabilities: i64,
    pub net_assets: i128,
    pub profit: i128,
    pub capacity: i64,
    pub facility: FacilityStage,
    pub energy_quote: i64,
    pub mining_quote: i64,
    pub inference_quote: i64,
    pub inference_demand: i64,
    pub insolvent: bool,
}

impl Overview {
    pub fn from_business(business: &Business) -> Result<Self, Error> {
        let accounts = business.accounts();
        let market = business.market();
        let capacity = business.capacity()?;
        Ok(Self {
            cash: accounts.cash(),
            equipment: accounts.equipment(),
            liabilities: accounts.payable().saturating_add(accounts.debt()),
            net_assets: i128::from(accounts.cash())
                + i128::from(accounts.equipment())
                + i128::from(accounts.coin_book())
                + i128::from(accounts.investment())
                - i128::from(accounts.payable())
                - i128::from(accounts.debt()),
            profit: accounts.profit(),
            capacity,
            facility: FacilityStage::from_capacity(capacity),
            energy_quote: market.power_cents_per_kwh,
            mining_quote: market.mining_cents_per_unit,
            inference_quote: market.inference_cents_per_unit,
            inference_demand: market.inference_demand,
            insolvent: business.insolvent(),
        })
    }
}

/// One-day operating estimate under the current published market and rival
/// policies. Agent premiums use expected reliability, never the hidden RNG
/// result. No next-day quote, dividend or speculative trade gain is exposed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatingPlan {
    pub mining_work: i64,
    pub coin_rewards: i64,
    pub inference_jobs: i64,
    pub expected_revenue: i128,
    pub expense: i128,
    pub expected_earnings: i128,
}

impl OperatingPlan {
    pub fn estimate(
        world: &crate::economy::shared::World,
        allocation: u8,
    ) -> Result<Self, Error> {
        let mut candidate = world.clone();
        candidate.allocate(allocation)?;
        let report = candidate.advance()?;
        let r = report.settlements[0].ok_or(Error::Insolvent)?;
        let agent_expected = i128::from(r.agent_jobs) * 12 * 80 / 100;
        let expected_revenue = i128::from(r.mining_revenue)
            + i128::from(r.inference_revenue)
            + agent_expected;
        let expense = i128::from(r.energy_cost)
            + i128::from(r.agent_cost)
            + i128::from(r.interest_cost)
            + i128::from(r.depreciation);
        Ok(Self {
            mining_work: r.mining_units,
            coin_rewards: report.coin_rewards[0],
            inference_jobs: r.inference_units,
            expected_revenue,
            expense,
            expected_earnings: expected_revenue - expense,
        })
    }
}

pub fn money(cents: i128) -> String {
    let magnitude = cents.unsigned_abs();
    let digits = (magnitude / 100).to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    let sign = if cents < 0 { "-" } else { "" };
    format!("{sign}${grouped}.{:02}", magnitude % 100)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::Hardware;

    #[test]
    fn money_is_exact_and_handles_extremes() {
        assert_eq!(money(0), "$0.00");
        assert_eq!(money(1_016_357), "$10,163.57");
        assert_eq!(money(-1), "-$0.01");
        assert!(money(i128::MIN).starts_with("-$"));
    }

    #[test]
    fn operating_preview_is_read_only_and_matches_known_settlement_terms() {
        use crate::economy::PowerRegion;
        use crate::economy::shared::World;
        let mut world = World::new(1_000_000, 42, PowerRegion::LowCost).unwrap();
        world.buy(Hardware::Efficient, 1).unwrap();
        world.set_agent_slots(10).unwrap();
        let before = world.clone();
        for allocation in [0, 50, 100] {
            let plan = OperatingPlan::estimate(&world, allocation).unwrap();
            assert_eq!(world, before);
            let mut actual = world.clone();
            actual.allocate(allocation).unwrap();
            let report = actual.advance().unwrap();
            let r = report.settlements[0].unwrap();
            assert_eq!(plan.mining_work, r.mining_units);
            assert_eq!(plan.coin_rewards, report.coin_rewards[0]);
            assert_eq!(plan.inference_jobs, r.inference_units);
            assert_eq!(
                plan.expected_revenue,
                i128::from(r.mining_revenue)
                    + i128::from(r.inference_revenue)
                    + i128::from(r.agent_jobs) * 12 * 80 / 100
            );
            assert_eq!(
                plan.expense,
                i128::from(r.energy_cost)
                    + i128::from(r.agent_cost)
                    + i128::from(r.interest_cost)
                    + i128::from(r.depreciation)
            );
            assert_eq!(
                plan.expected_earnings,
                plan.expected_revenue - plan.expense
            );
        }
    }

    #[test]
    fn snapshot_reflects_real_accounts() {
        let mut business = Business::new(1_000_000, 42).unwrap();
        business.buy(Hardware::Balanced, 2).unwrap();
        let view = Overview::from_business(&business).unwrap();
        assert_eq!(view.cash, 760_000);
        assert_eq!(view.net_assets, 1_000_000);
        assert_eq!(view.capacity, 60);
        assert_eq!(view.energy_quote, business.market().power_cents_per_kwh);
    }

    #[test]
    fn facility_boundaries_and_purchases() {
        for (capacity, stage) in [
            (0, FacilityStage::Empty),
            (1, FacilityStage::Compact),
            (29, FacilityStage::Compact),
            (30, FacilityStage::Rack),
            (119, FacilityStage::Rack),
            (120, FacilityStage::Expanded),
            (i64::MAX, FacilityStage::Expanded),
        ] {
            assert_eq!(FacilityStage::from_capacity(capacity), stage);
        }
        let mut business = Business::new(1_000_000, 42).unwrap();
        assert_eq!(
            Overview::from_business(&business).unwrap().facility,
            FacilityStage::Empty
        );
        business.buy(Hardware::Entry, 1).unwrap();
        assert_eq!(
            Overview::from_business(&business).unwrap().facility,
            FacilityStage::Compact
        );
        business.buy(Hardware::Balanced, 1).unwrap();
        assert_eq!(
            Overview::from_business(&business).unwrap().facility,
            FacilityStage::Rack
        );
        business.buy(Hardware::Balanced, 3).unwrap();
        assert_eq!(
            Overview::from_business(&business).unwrap().facility,
            FacilityStage::Expanded
        );
    }

    #[test]
    fn preferences_are_independent_of_economy() {
        let business = Business::new(10_000, 42).unwrap();
        let before = Overview::from_business(&business).unwrap();
        for theme in [Theme::Dark, Theme::Light] {
            for density in [Density::Comfortable, Density::Standard, Density::Compact] {
                let prefs = Preferences { theme, density };
                assert_ne!(prefs.theme.palette().canvas, prefs.theme.palette().text);
                assert!(prefs.density.row_height() >= 32);
                assert_eq!(Overview::from_business(&business).unwrap(), before);
            }
        }
    }
}
