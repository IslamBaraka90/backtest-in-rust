use crate::{Result, account::replay, fill::COSTS, signal::plans, yahoo::Bar};
use serde::Serialize;
// This is the fixed shortlist, chosen before opening any final sessions.
pub const RULES: [usize; 4] = [3, 5, 10, 20];
pub const WARMUP: usize = 20;
pub const FIRST_TEST: usize = 60;
pub const BLOCK: usize = 20;
pub const BOUNDARY: usize = 200;
#[derive(Clone, Copy)]
pub enum Mode {
    Rolling,
    Expanding,
}
pub fn training_start(stop: usize, mode: Mode) -> usize {
    match mode {
        Mode::Rolling => WARMUP.max(stop.saturating_sub(40)),
        Mode::Expanding => WARMUP,
    }
}
#[derive(Serialize)]
pub struct Candidate {
    pub window: usize,
    pub ending: i64,
    pub pattern: String,
}
pub fn rank(history: &[Bar], mode: Mode) -> Result<Vec<Candidate>> {
    if history.len() < FIRST_TEST {
        return Err("Collect 60 sessions".into());
    }
    let start = training_start(history.len(), mode);
    let mut candidates = vec![];
    for window in RULES {
        let orders = plans(history, window)?;
        let ledger = replay(&history[start..], &orders[start..], COSTS)?;
        let ending = ledger.last().unwrap().equity;
        let pattern = ledger
            .iter()
            .map(|r| if r.shares == 1 { '1' } else { '0' })
            .collect();
        candidates.push(Candidate {
            window,
            ending,
            pattern,
        });
    }
    candidates.sort_by_key(|r| (-r.ending, r.window));
    Ok(candidates)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rolling_moves() {
        assert_eq!(training_start(80, Mode::Rolling), 40);
        assert_eq!(training_start(80, Mode::Expanding), 20);
    }
}
