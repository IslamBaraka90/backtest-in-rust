//! Resample the same calendar for the entire contest, including adaptive rules.
use crate::{
    Result,
    account::{INITIAL_CASH, Row, replay},
    adjust::adjust,
    fill::COSTS,
    walk::{orders, walk},
    windows::*,
    yahoo::Bar,
};
use serde_json::{Value, json};
pub struct Entry {
    pub name: String,
    pub changes: Vec<i64>,
}
fn entry(name: String, ledger: Vec<Row>) -> Entry {
    let mut previous = INITIAL_CASH;
    let mut changes = vec![];
    for row in ledger {
        changes.push(row.equity - previous);
        previous = row.equity;
    }
    Entry { name, changes }
}
pub fn contest(history: &[Bar]) -> Result<Vec<Entry>> {
    let mut entries = vec![];
    for window in RULES {
        let plans = orders(history, FIRST_TEST, history.len(), window)?;
        let ledger = replay(&history[FIRST_TEST..], &plans, COSTS)?;
        entries.push(entry(format!("SMA {window}"), ledger));
    }
    for (name, mode) in [("rolling", Mode::Rolling), ("expanding", Mode::Expanding)] {
        entries.push(entry(name.into(), walk(history, mode)?.ledger));
    }
    Ok(entries)
}
fn sample_dates(days: usize, length: usize, seed: &mut u64) -> Vec<usize> {
    let mut dates = vec![];
    while dates.len() < days {
        *seed = *seed * 16807 % 2147483647;
        let start = (*seed as f64 / 2147483647. * days as f64) as usize;
        for offset in 0..length.min(days - dates.len()) {
            dates.push((start + offset) % days);
        }
    }
    dates
}
pub fn reality(entries: &[Entry]) -> Result<Value> {
    let draws = 999;
    let length = 5;
    let days = entries.first().ok_or("No entries")?.changes.len();
    if days < length || entries.iter().any(|e| e.changes.len() != days) {
        return Err("Align the contest first".into());
    }
    let mut seed = 24601;
    let totals: Vec<i64> = entries.iter().map(|e| e.changes.iter().sum()).collect();
    let best = *totals.iter().max().unwrap();
    let winner = totals.iter().position(|&x| x == best).unwrap();
    let mut wins = 0;
    let mut hits = vec![0; entries.len()];
    for _ in 0..draws {
        let dates = sample_dates(days, length, &mut seed);
        let mut largest = i64::MIN;
        for (j, e) in entries.iter().enumerate() {
            let sampled: i64 = dates.iter().map(|&i| e.changes[i]).sum();
            let excess = sampled - totals[j];
            largest = largest.max(excess);
            if excess >= totals[j] {
                hits[j] += 1;
            }
        }
        if largest >= best {
            wins += 1;
        }
    }
    let probability = |count: i32| f64::from(count + 1) / f64::from(draws + 1);
    let p: Vec<_> = hits.into_iter().map(probability).collect();
    let trials: Vec<_> = entries
        .iter()
        .enumerate()
        .map(|(j, e)| json!({"name":e.name,"p":p[j],"cents":totals[j]}))
        .collect();
    Ok(
        json!({"trials":trials,"corrected":adjust(&p,0.05)?,"wins":wins,"draws":draws,"length":length,"winner":entries[winner].name,"searchP":probability(wins)}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reproduce_the_shared_draws() {
        let bars = crate::prices::practice().bars;
        let r = reality(&contest(&bars[..200]).unwrap()).unwrap();
        assert_eq!(r["wins"], 442);
        assert_eq!(r["searchP"], 0.443);
    }
}
