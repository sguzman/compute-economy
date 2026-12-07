use compute_economy::Ledger;

fn main() {
    let mut ledger = Ledger::new(100_000).expect("valid opening capital");
    ledger.earn(12_000).expect("valid revenue");
    ledger.spend(4_500).expect("valid expense");
    println!(
        "Compute Economy | foundation smoke test | cash={} cents | profit={} cents | balanced={}",
        ledger.cash(),
        ledger.profit(),
        ledger.balanced()
    );
}
