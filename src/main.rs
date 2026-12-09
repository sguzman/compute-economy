use compute_economy::economy::{Business, Hardware};

fn main() {
    compute_economy::stress::report();
    compute_economy::balance::report();
    compute_economy::capital::report();

    let mut firm = Business::new(1_000_000, 42).expect("valid starting capital");
    firm.buy(Hardware::Balanced, 2)
        .expect("affordable equipment");
    println!("Compute Economy | 30-day headless demonstration | cents");
    for _ in 0..30 {
        let market = firm.market();
        let capacity = firm.capacity().expect("valid capacity");
        let inference = if market.inference_cents_per_unit > market.mining_cents_per_unit {
            market.inference_demand.min(capacity)
        } else {
            0
        };
        let mining_percent = ((capacity - inference) * 100 / capacity) as u8;
        firm.allocate(mining_percent).expect("valid allocation");
        let report = firm.advance().expect("valid settlement");
        println!(
            "day {:02} | mining {:4} | AI {:4} | power {:4} | cash {}",
            report.day,
            report.mining_revenue,
            report.inference_revenue,
            report.energy_cost,
            report.cash
        );
        if firm.insolvent() {
            println!("Insolvent: unpaid energy bill {}", report.unpaid);
            break;
        }
    }
    println!(
        "profit={} cents | equipment={} cents | balanced={}",
        firm.accounts().profit(),
        firm.accounts().equipment(),
        firm.accounts().balanced()
    );
}
