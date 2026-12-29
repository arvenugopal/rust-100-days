// Day 017: Methods & impl Blocks
// Methods live in an `impl` block and take `self` in one of three forms:
//   &self      read the value
//   &mut self  change the value
//   self       take ownership (consume it)

#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    pub owner: String,
    pub balance: i64, // in paise or cents, so no float rounding
}

impl Account {
    /// &self: read-only.
    pub fn is_overdrawn(&self) -> bool {
        self.balance < 0
    }

    /// Exercise: can `amount` be withdrawn while keeping at least `min_balance`?
    pub fn can_withdraw(&self, amount: i64, min_balance: i64) -> bool {
        amount > 0 && self.balance - amount >= min_balance
    }

    /// &mut self: change the account.
    pub fn deposit(&mut self, amount: i64) {
        self.balance += amount;
    }

    pub fn withdraw(&mut self, amount: i64) -> bool {
        if self.can_withdraw(amount, 0) {
            self.balance -= amount;
            true
        } else {
            false
        }
    }

    /// self: consume the account and turn it into a closing statement.
    pub fn close(self) -> String {
        format!("{} closed with {}", self.owner, self.balance)
    }
}

fn main() {
    let mut acc = Account {
        owner: "Asha".into(),
        balance: 1_000,
    };
    println!("overdrawn? {}", acc.is_overdrawn()); // auto-borrows &acc
    acc.deposit(500); // auto-borrows &mut acc
    println!("withdraw 2000: {}", acc.withdraw(2_000));
    println!("withdraw 1200: {}", acc.withdraw(1_200));
    println!(
        "can withdraw 200 keeping 100? {}",
        acc.can_withdraw(200, 100)
    );
    let statement = acc.close(); // acc moved; can't use it after this
    println!("{statement}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(balance: i64) -> Account {
        Account {
            owner: "t".into(),
            balance,
        }
    }

    #[test]
    fn reads() {
        assert!(account(-1).is_overdrawn());
        assert!(!account(0).is_overdrawn());
    }

    #[test]
    fn withdraw_rules() {
        let a = account(1_000);
        assert!(a.can_withdraw(900, 100));
        assert!(!a.can_withdraw(901, 100));
        assert!(!a.can_withdraw(0, 0));
        assert!(!a.can_withdraw(-5, 0));
    }

    #[test]
    fn mutates_then_consumes() {
        let mut a = account(100);
        a.deposit(50);
        assert!(!a.withdraw(500));
        assert!(a.withdraw(150));
        assert_eq!(a.close(), "t closed with 0");
    }
}
