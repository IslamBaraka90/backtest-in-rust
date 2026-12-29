//! A hypothetical all-planned-fills cash check, independent of the daily replay.
use crate::fill::OFFER;
use serde::Serialize;
#[derive(Serialize, Debug)]
pub struct Level {
    pub price: u32,
    pub available: u32,
    pub ahead: u32,
}
const OFFERS: [Level; 2] = [
    Level {
        price: 1000,
        available: 40,
        ahead: 25,
    },
    Level {
        price: 1002,
        available: 85,
        ahead: 0,
    },
];

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Ticket {
    pub limit: u32,
    pub cash: i64,
    pub proposed: Vec<(u32, u32)>,
    pub bill: i64,
    pub short: i64,
    pub filled: u32,
    pub cancelled: u32,
    pub charged: i64,
    pub paid: i64,
    pub cash_left: i64,
}
pub fn book(limit: u32, wallet: u32) -> Ticket {
    let cash = i64::from(wallet);
    let mut proposed = Vec::new();
    let mut left = 100;
    let mut subtotal = 0;
    for level in &OFFERS {
        if level.price > limit || left == 0 {
            break;
        }
        let available = level.available.saturating_sub(level.ahead);
        let take = left.min(available);
        if take > 0 {
            proposed.push((take, level.price));
        }
        subtotal += i64::from(take) * i64::from(level.price);
        left -= take;
    }
    let fee = if left < 100 { OFFER.fee } else { 0 };
    let bill = subtotal + fee;
    // Policy for this exercise: reject the entire plan before debiting a cent.
    let short = (bill - cash).max(0);
    let (filled, paid, charged) = if bill > cash {
        (0, 0, 0)
    } else {
        (100 - left, bill, fee)
    };
    Ticket {
        limit,
        cash,
        proposed,
        bill,
        short,
        filled,
        cancelled: 100 - filled,
        charged,
        paid,
        cash_left: cash - paid,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_affordable_level() {
        let r = book(999, 100000);
        assert_eq!((r.filled, r.paid, r.cash_left), (0, 0, 100000));
    }
    #[test]
    fn single_level() {
        let r = book(1000, 100000);
        assert_eq!((r.filled, r.cancelled, r.paid), (15, 85, 15005));
    }
    #[test]
    fn one_cent_short() {
        let r = book(1002, 100174);
        assert_eq!(
            (r.short, r.filled, r.charged, r.cash_left),
            (1, 0, 0, 100174)
        );
    }
    #[test]
    fn exact_cash() {
        let r = book(1002, 100175);
        assert_eq!(
            (r.paid, r.filled, r.charged, r.cash_left),
            (100175, 100, 5, 0)
        );
    }
}
