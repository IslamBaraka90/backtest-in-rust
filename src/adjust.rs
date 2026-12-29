//! Four testing procedures. Return zero-based indexes in increasing p order.
use crate::Result;
use serde_json::{Value, json};
pub fn adjust(values: &[f64], alpha: f64) -> Result<Value> {
    if values.is_empty()
        || !values
            .iter()
            .chain([&alpha])
            .all(|p| (0.0..=1.0).contains(p))
    {
        return Err("Use probabilities between zero and one".into());
    }
    let size = values.len();
    let mut order: Vec<_> = (0..size).collect();
    order.sort_by(|a, b| values[*a].total_cmp(&values[*b]));
    let simple: Vec<_> = order
        .iter()
        .filter(|&&i| values[i] <= alpha / size as f64)
        .collect();
    let mut holm = vec![];
    for &i in &order {
        if values[i] > alpha / (size - holm.len()) as f64 {
            break;
        }
        holm.push(i);
    }
    let step_up = |factor: f64| {
        let mut last = 0;
        for (k, &i) in order.iter().enumerate() {
            let rank = k + 1;
            if values[i] <= alpha * rank as f64 / (size as f64 * factor) {
                last = rank;
            }
        }
        &order[..last]
    };
    let harmonic = (1..=size).map(|i| 1. / i as f64).sum();
    Ok(json!({"Bonferroni":simple,"Holm":holm,"BH":step_up(1.),"BY":step_up(harmonic)}))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn step_up_can_reach_past_a_miss() {
        let out = adjust(&[0.003, 0.021, 0.026, 0.044, 0.17], 0.05).unwrap();
        assert_eq!(out["BH"], json!([0, 1, 2]));
        assert_eq!(out["BY"], json!([0]));
        assert!(adjust(&[f64::NAN], 0.05).is_err());
    }
}
