//! Freeze a rule, costs and the development history before inspecting the holdout.
use crate::{
    Result,
    account::replay,
    fill::COSTS,
    score::{hold, score},
    walk::orders,
    windows::*,
    yahoo::{Bar, Feed},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub fn history_id(past: &[Bar]) -> Result<String> {
    let body = serde_json::to_vec(past)?;
    Ok(Sha256::digest(body)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
pub fn lock(symbol: &str, past: &[Bar]) -> Result<Value> {
    if past.len() != BOUNDARY {
        return Err("Expected exactly 200 development sessions".into());
    }
    let mut ranked = vec![];
    for window in RULES {
        let plans = orders(past, FIRST_TEST, BOUNDARY, window)?;
        let ledger = replay(&past[FIRST_TEST..], &plans, COSTS)?;
        ranked.push((window, score(&ledger)?.ending));
    }
    ranked.sort_by_key(|&(window, ending)| (-ending, window));
    let winner = ranked[0].0;
    let rows: Vec<_> = ranked
        .iter()
        .map(|&(window, ending)| json!({"window":window,"ending":ending}))
        .collect();
    Ok(
        json!({"symbol":symbol,"through":past[BOUNDARY-1].day,"window":winner,"costs":{"halfSpread":COSTS.half_spread,"slippage":COSTS.slippage,"fee":COSTS.fee},"ranked":rows,"historyId":history_id(past)?}),
    )
}
pub fn reveal(feed: &Feed, saved: &Value) -> Result<Value> {
    let bars = &feed.bars;
    if bars.len() != BOUNDARY + 52 {
        return Err("Expected 52 holdout sessions".into());
    }
    let current = lock(&feed.symbol, &bars[..BOUNDARY])?;
    if *saved != current {
        return Err("History, costs or selection changed. Review the plan.".into());
    }
    let window = current["window"].as_u64().unwrap() as usize;
    let orders = orders(bars, BOUNDARY, bars.len(), window)?;
    let test = &bars[BOUNDARY..];
    let ledger = replay(test, &orders, COSTS)?;
    let baseline = hold(test, &bars[BOUNDARY - 1].day)?;
    Ok(
        json!({"ledger":ledger,"baseline":baseline,"stats":score(&ledger)?,"hold":score(&baseline)?}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_the_plan_fails() {
        let f = crate::prices::practice();
        let mut plan = lock("DEMO", &f.bars[..BOUNDARY]).unwrap();
        assert_eq!(plan["window"], 10);
        assert_eq!(reveal(&f, &plan).unwrap()["stats"]["ending"], 99710);
        plan["costs"]["fee"] = json!(0);
        assert!(reveal(&f, &plan).is_err());
    }
    #[test]
    fn future_prices_do_not_change_the_lock() {
        let mut f = crate::prices::practice();
        let id = lock("DEMO", &f.bars[..BOUNDARY]).unwrap();
        f.bars[201].close += 0.01;
        assert_eq!(id, lock("DEMO", &f.bars[..BOUNDARY]).unwrap());
    }
}
