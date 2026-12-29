//! One price, whole shares, integer cents. Only a fill earns a fee.
use crate::Result;
use serde::Serialize;

#[derive(Clone, Copy)]
pub struct Costs {
    pub half_spread: i64,
    pub slippage: i64,
    pub fee: i64,
}
pub const COSTS: Costs = Costs {
    half_spread: 2,
    slippage: 1,
    fee: 5,
};
pub const OFFER: Costs = Costs {
    half_spread: 0,
    slippage: 0,
    fee: 5,
};
#[derive(Debug, Serialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Buy,
    Sell,
}
#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Fill {
    pub side: Side,
    pub requested: u32,
    pub filled: u32,
    pub cancelled: u32,
    pub price: i64,
    pub charged: i64,
    pub share_change: i64,
    pub cash_change: i64,
}

pub fn execute(
    side: Side,
    requested: u32,
    available: u32,
    ahead: u32,
    reference: i64,
    costs: Costs,
) -> Result<Fill> {
    let remaining = available.saturating_sub(ahead);
    let filled = requested.min(remaining);
    let cancelled = requested - filled;
    let sign = match side {
        Side::Buy => 1,
        Side::Sell => -1,
    };
    if reference <= 0 || costs.half_spread < 0 || costs.slippage < 0 || costs.fee < 0 {
        return Err("Invalid price or costs".into());
    }
    let friction = costs
        .half_spread
        .checked_add(costs.slippage)
        .ok_or("Costs too large")?;
    let price = reference
        .checked_add(sign * friction)
        .filter(|p| *p > 0)
        .ok_or("Invalid execution price")?;
    let charged = if filled > 0 { costs.fee } else { 0 };
    let share_change = sign * i64::from(filled);
    let cash_change = price
        .checked_mul(-share_change)
        .and_then(|v| v.checked_sub(charged))
        .ok_or("Order too large")?;
    Ok(Fill {
        side,
        requested,
        filled,
        cancelled,
        price,
        charged,
        share_change,
        cash_change,
    })
}
pub fn receipt(available: u32, ahead: u32) -> Fill {
    execute(Side::Buy, 100, available, ahead, 1000, OFFER).expect("fixed order fits in cents")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queued() {
        let r = receipt(40, 25);
        assert_eq!((r.filled, r.cancelled, r.cash_change), (15, 85, -15005));
    }
    #[test]
    fn empty_offer() {
        for ahead in [40, 41, u32::MAX] {
            assert_eq!(receipt(40, ahead).charged, 0);
        }
    }
    #[test]
    fn overflow_is_an_error() {
        assert!(execute(Side::Buy, 2, 2, 0, i64::MAX, OFFER).is_err());
    }
}
