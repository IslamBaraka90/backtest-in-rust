use crate::{
    Result,
    account::{INITIAL_CASH, Row, replay},
    fill::COSTS,
    signal::Decision,
    yahoo::Bar,
};
use serde::Serialize;
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub ending: i64,
    pub trades: usize,
    pub fees: i64,
    pub maximum_drawdown: f64,
    pub drawdowns: Vec<f64>,
}
pub fn score(ledger: &[Row]) -> Result<Stats> {
    let ending = ledger.last().ok_or("Empty account")?.equity;
    let mut peak = INITIAL_CASH;
    let mut drawdowns = vec![];
    let mut trades = 0;
    let mut fees = 0;
    let mut worst = 0.0_f64;
    for row in ledger {
        peak = peak.max(row.equity);
        let dip = row.equity as f64 / peak as f64 - 1.;
        drawdowns.push(dip);
        worst = worst.min(dip);
        if let Some(fill) = &row.trade {
            trades += 1;
            fees += fill.charged;
        }
    }
    Ok(Stats {
        ending,
        trades,
        fees,
        maximum_drawdown: worst,
        drawdowns,
    })
}
pub fn hold(bars: &[Bar], decided: &str) -> Result<Vec<Row>> {
    let plan = Decision {
        decided: decided.into(),
        target: Some(1),
        observation: None,
        window: None,
    };
    replay(bars, &vec![Some(plan); bars.len()], COSTS)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_entry_no_invented_sale() {
        let bars = crate::prices::practice().bars;
        let l = hold(&bars[60..200], &bars[59].day).unwrap();
        let s = score(&l).unwrap();
        assert_eq!((s.trades, s.fees), (1, 5));
        assert!(s.maximum_drawdown < 0.);
    }
}
