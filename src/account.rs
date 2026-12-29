use crate::{
    Result,
    fill::{Costs, Fill, Side, execute},
    prices::cents,
    signal::Decision,
    yahoo::Bar,
};
use serde::Serialize;
pub const INITIAL_CASH: i64 = 100_000;
#[derive(Serialize, Debug)]
pub struct Row {
    pub day: String,
    pub plan: Option<Decision>,
    pub trade: Option<Fill>,
    pub cash: i64,
    pub shares: i64,
    pub equity: i64,
}
pub fn replay(bars: &[Bar], plans: &[Option<Decision>], costs: Costs) -> Result<Vec<Row>> {
    if bars.len() != plans.len() {
        return Err("One plan per morning".into());
    }
    let mut cash = INITIAL_CASH;
    let mut shares = 0;
    let mut ledger = Vec::new();
    for (bar, plan) in bars.iter().zip(plans) {
        if plan.as_ref().is_some_and(|p| p.decided >= bar.day) {
            return Err("Decision must precede the open".into());
        }
        let target = plan.as_ref().and_then(|p| p.target).unwrap_or(shares);
        if !matches!(target, 0 | 1) {
            return Err("Choose cash or one share".into());
        }
        let change = target - shares;
        let mut trade = None;
        if change != 0 {
            let side = if change > 0 { Side::Buy } else { Side::Sell };
            let fill = execute(side, 1, 1, 0, cents(bar.open), costs)?;
            if cash + fill.cash_change < 0 {
                return Err("Insufficient cash".into());
            }
            cash += fill.cash_change;
            shares += fill.share_change;
            trade = Some(fill);
        }
        let equity = cash + shares * cents(bar.close);
        ledger.push(Row {
            day: bar.day.clone(),
            plan: plan.clone(),
            trade,
            cash,
            shares,
            equity,
        });
    }
    Ok(ledger)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        fill::COSTS,
        prices::practice,
        signal::{plans, signals},
    };
    #[test]
    fn january_ninth() {
        let bars = practice().bars;
        let orders = plans(&bars, 5).unwrap();
        let ledger = replay(&bars, &orders, COSTS).unwrap();
        assert_eq!(ledger[5].day, "2024-01-09");
        assert_eq!(ledger[5].equity, 99_838);
        assert_eq!(ledger[5].cash, 89_629);
    }
    #[test]
    fn reject_same_day() {
        let bars = practice().bars;
        let same = signals(&bars[..1], 1).unwrap();
        assert!(replay(&bars[..1], &[Some(same[0].clone())], COSTS).is_err());
    }
}
