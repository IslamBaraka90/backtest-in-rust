//! Walk both reference trees. Match every key, array index, date and cent.
use crate::{Result, fill::receipt, report::report};
use serde_json::{Value, json};

fn compare(actual: &Value, expected: &Value, path: &str) -> Result<()> {
    match (actual, expected) {
        (Value::Object(a), Value::Object(b)) if a.keys().eq(b.keys()) => {
            for (key, item) in b {
                compare(&a[key], item, &format!("{path}.{key}"))?;
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                compare(x, y, &format!("{path}[{i}]"))?;
            }
        }
        (Value::Number(a), Value::Number(b)) => {
            let x = a.as_f64().unwrap();
            let y = b.as_f64().unwrap();
            if x != y && (y.fract() == 0.0 || (x - y).abs() > 1e-10) {
                return Err(format!("{path}: expected {y}, got {x}").into());
            }
        }
        _ if actual == expected => {}
        _ => return Err(format!("{path}: changed shape or value").into()),
    }
    Ok(())
}
pub fn verify() -> Result<(usize, usize, usize)> {
    let practice = report("DEMO", None)?;
    let final_run = report("DEMO", practice["plan"]["historyId"].as_str())?;
    let original = json!(receipt(40, 0));
    for lang in ["node", "python"] {
        let file = std::fs::read(format!("reference/{lang}-demo.json"))?;
        let expected: Value = serde_json::from_slice(&file)?;
        compare(&original, &expected["receipt"], "receipt")?;
        compare(&practice, &expected["practice"], "practice")?;
        compare(&final_run, &expected["final"], "final")?;
    }
    Ok((
        practice["bars"].as_array().unwrap().len(),
        practice["forward"]["ledger"].as_array().unwrap().len(),
        final_run["ledger"].as_array().unwrap().len(),
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_languages() {
        assert_eq!(verify().unwrap(), (200, 140, 52));
    }
    #[test]
    fn one_bad_cent() {
        assert!(compare(&json!({"cash":10}), &json!({"cash":11}), "ledger").is_err());
    }
}
