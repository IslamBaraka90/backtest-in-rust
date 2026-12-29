//! Select repeatedly. Keep cash and shares between blocks.
use crate::{
    Result,
    account::{Row, replay},
    fill::COSTS,
    signal::{Decision, signals},
    windows::*,
    yahoo::Bar,
};
use serde::Serialize;
pub fn orders(
    bars: &[Bar],
    start: usize,
    end: usize,
    window: usize,
) -> Result<Vec<Option<Decision>>> {
    if window == 0 || window > start || start >= end || end > bars.len() {
        return Err("Check dates and window".into());
    }
    let mut out = vec![];
    for i in start..end {
        let seen = &bars[i - window..i];
        let mut decision = signals(seen, window)?.pop().unwrap();
        decision.window = Some(window);
        out.push(Some(decision));
    }
    Ok(out)
}
#[derive(Serialize)]
pub struct Fit {
    pub from: String,
    pub through: String,
    pub first: String,
    pub last: String,
    pub winner: usize,
    pub ranking: Vec<Candidate>,
}
#[derive(Serialize)]
pub struct Walk {
    pub fits: Vec<Fit>,
    pub ledger: Vec<Row>,
}
pub fn walk(bars: &[Bar], mode: Mode) -> Result<Walk> {
    if bars.len() <= FIRST_TEST {
        return Err("No test morning".into());
    }
    let mut fits = vec![];
    let mut plans = Vec::new();
    for start in (FIRST_TEST..bars.len()).step_by(BLOCK) {
        let end = (start + BLOCK).min(bars.len());
        let past = &bars[..start];
        let ranking = rank(past, mode)?;
        let winner = ranking[0].window;
        let from = past[training_start(start, mode)].day.clone();
        let through = past[start - 1].day.clone();
        fits.push(Fit {
            from,
            through,
            first: bars[start].day.clone(),
            last: bars[end - 1].day.clone(),
            winner,
            ranking,
        });
        plans.extend(orders(bars, start, end, winner)?);
    }
    let ledger = replay(&bars[FIRST_TEST..], &plans, COSTS)?;
    Ok(Walk { fits, ledger })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keep_one_account() {
        let f = crate::prices::practice();
        let w = walk(&f.bars[..BOUNDARY], Mode::Rolling).unwrap();
        assert_eq!(w.fits.len(), 7);
        assert_eq!(w.ledger.len(), 140);
        assert_eq!(w.ledger.last().unwrap().equity, 99988);
    }
}
