//! A close produces a plan for a later morning.
use crate::{Result, prices::cents, yahoo::Bar};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Decision {
    pub decided: String,
    pub target: Option<i64>,
    #[serde(flatten)]
    pub observation: Option<Observation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<usize>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Observation {
    pub close: f64,
    pub average: Option<f64>,
}
pub fn signals(bars: &[Bar], window: usize) -> Result<Vec<Decision>> {
    if window == 0 {
        return Err("Use a positive window".into());
    }
    let closes: Vec<_> = bars.iter().map(|bar| cents(bar.close)).collect();
    let mut decisions = Vec::new();
    for (i, bar) in bars.iter().enumerate() {
        let mut average = None;
        let mut target = None;
        if i + 1 >= window {
            let slice = &closes[i + 1 - window..=i];
            let total: i64 = slice.iter().sum();
            average = Some(total as f64 / window as f64 / 100.);
            target = Some(i64::from(closes[i] * window as i64 > total));
        }
        let observation = Some(Observation {
            close: closes[i] as f64 / 100.,
            average,
        });
        decisions.push(Decision {
            decided: bar.day.clone(),
            target,
            observation,
            window: None,
        });
    }
    Ok(decisions)
}
pub fn order_at(decisions: &[Decision], i: usize) -> Option<Decision> {
    let yesterday = i.checked_sub(1)?;
    decisions.get(yesterday).cloned()
}
pub fn plans(bars: &[Bar], window: usize) -> Result<Vec<Option<Decision>>> {
    let decisions = signals(bars, window)?;
    Ok((0..bars.len()).map(|i| order_at(&decisions, i)).collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tie_means_cash() {
        let mut tape = crate::prices::practice().bars;
        for b in &mut tape[..3] {
            b.close = 10.01;
        }
        let d = signals(&tape[..3], 3).unwrap();
        assert!(order_at(&d, 0).is_none());
        assert_eq!(d[1].target, None);
        assert_eq!(d[2].target, Some(0));
    }
}
