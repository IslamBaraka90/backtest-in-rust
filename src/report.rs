//! Build the same report for the CLI, viewer and cross-language test.
use crate::{
    Result,
    account::replay,
    combinations::combinations,
    fill::COSTS,
    folds::{cards, split},
    lock::{lock, reveal},
    prices::prices,
    score::{hold, score},
    search::{contest, reality},
    signal::plans,
    walk::walk,
    windows::*,
};
use serde_json::{Value, json};
pub fn report(symbol: &str, open_id: Option<&str>) -> Result<Value> {
    let feed = prices(symbol)?;
    let past = &feed.bars[..BOUNDARY];
    let plan = lock(symbol, past)?;
    if let Some(history_id) = open_id {
        if plan["historyId"] != history_id {
            return Err("History changed. Review the setting first.".into());
        }
        return reveal(&feed, &plan);
    }
    let decisions = crate::signal::signals(past, 5)?;
    let account = replay(past, &plans(past, 5)?, COSTS)?;
    let forward = walk(past, Mode::Rolling)?;
    let passive = hold(&past[FIRST_TEST..], &past[FIRST_TEST - 1].day)?;
    let rows = cards(past);
    let mut folds = vec![];
    for group in 0..4 {
        folds.push(split(&rows, &[group], 1)?.counts());
    }
    let mut data = json!({"symbol":symbol,"source":feed.source,"dividends":feed.dividends,
 "bars":past,"decisions":decisions,"account":account,"forward":forward,
 "passive":passive,"stats":score(&forward.ledger)?,"folds":folds,"pairs":combinations(&rows)?,
 "search":reality(&contest(past)?)?,"plan":plan});
    if let Some(stamp) = feed.fetched_at {
        data["fetchedAt"] = json!(stamp);
    }
    Ok(data)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sealed_report() {
        let r = report("DEMO", None).unwrap();
        assert_eq!(r["bars"].as_array().unwrap().len(), 200);
        assert!(r.get("final").is_none());
        assert!(report("DEMO", Some("old")).is_err());
    }
}
