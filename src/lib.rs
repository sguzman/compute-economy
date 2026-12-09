//! Minimal balanced-ledger kernel; amounts are integer cents.
pub mod balance;
pub mod capital;
pub mod economy;
pub mod presentation;
pub mod session;
pub mod stress;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ledger {
    cash: i64,
    equity: i64,
    income: i64,
    expense: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    NegativeAmount,
    Overflow,
    InsufficientCash,
    InvalidAllocation,
    Insolvent,
    ContractActive,
    GridCapacityExceeded,
    InsufficientInventory,
    AgentLimitExceeded,
    CreditLimitExceeded,
    RepaymentExceedsDebt,
    InvalidCompany,
    AlreadyOwned,
}

impl Ledger {
    pub fn new(capital: i64) -> Result<Self, Error> {
        if capital < 0 {
            return Err(Error::NegativeAmount);
        }
        Ok(Self {
            cash: capital,
            equity: capital,
            income: 0,
            expense: 0,
        })
    }

    pub fn cash(&self) -> i64 {
        self.cash
    }

    pub fn profit(&self) -> i128 {
        i128::from(self.income) - i128::from(self.expense)
    }

    pub fn balanced(&self) -> bool {
        i128::from(self.cash) == i128::from(self.equity) + self.profit()
    }

    pub fn earn(&mut self, cents: i64) -> Result<(), Error> {
        if cents < 0 {
            return Err(Error::NegativeAmount);
        }
        let cash = self.cash.checked_add(cents).ok_or(Error::Overflow)?;
        let income = self.income.checked_add(cents).ok_or(Error::Overflow)?;
        self.cash = cash;
        self.income = income;
        Ok(())
    }

    pub fn spend(&mut self, cents: i64) -> Result<(), Error> {
        if cents < 0 {
            return Err(Error::NegativeAmount);
        }
        if cents > self.cash {
            return Err(Error::InsufficientCash);
        }
        let expense = self.expense.checked_add(cents).ok_or(Error::Overflow)?;
        self.cash -= cents;
        self.expense = expense;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settlement_balances() {
        let mut ledger = Ledger::new(10_000).unwrap();
        ledger.earn(2_500).unwrap();
        ledger.spend(800).unwrap();
        assert_eq!(ledger.cash(), 11_700);
        assert_eq!(ledger.profit(), 1_700);
        assert!(ledger.balanced());
    }

    #[test]
    fn rejection_is_atomic() {
        let mut ledger = Ledger::new(100).unwrap();
        let prior = ledger;
        assert_eq!(ledger.spend(101), Err(Error::InsufficientCash));
        assert_eq!(ledger.earn(-1), Err(Error::NegativeAmount));
        assert_eq!(ledger.spend(-1), Err(Error::NegativeAmount));
        assert_eq!(ledger, prior);
        assert_eq!(Ledger::new(-1), Err(Error::NegativeAmount));
    }

    #[test]
    fn overflow_is_atomic() {
        let mut ledger = Ledger::new(i64::MAX).unwrap();
        let prior = ledger;
        assert_eq!(ledger.earn(1), Err(Error::Overflow));
        assert_eq!(ledger, prior);
        assert!(ledger.balanced());
    }
}
