//! Companies belong to dates. Missing files must not shrink the roster.
use crate::{
    Result,
    prices::{local, sessions},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
#[derive(Serialize, Deserialize)]
pub struct Member {
    pub code: String,
    pub name: String,
    pub from: String,
    pub until: String,
}
pub fn members(day: &str) -> Result<Vec<Member>> {
    if day.parse::<chrono::NaiveDate>()?.to_string() != day || !day.starts_with("2024-") {
        return Err("Choose a 2024 date".into());
    }
    let stocks: Vec<Member> = serde_json::from_str(include_str!("../data/dow-2024.json"))?;
    Ok(stocks
        .into_iter()
        .filter(|s| s.from.as_str() <= day && day < s.until.as_str())
        .collect())
}
fn codes(stocks: &[Member]) -> Vec<&str> {
    stocks.iter().map(|s| s.code.as_str()).collect()
}
pub fn compare(day: &str) -> Result<Value> {
    let now = members(day)?;
    let later = members("2024-12-31")?;
    let then = codes(&now);
    let end = codes(&later);
    let omitted: Vec<_> = then.iter().filter(|c| !end.contains(c)).collect();
    let premature: Vec<_> = end.iter().filter(|c| !then.contains(c)).collect();
    Ok(json!({"omitted":omitted,"premature":premature}))
}
pub fn coverage(day: &str) -> Result<Value> {
    if !sessions().iter().any(|d| d == day) {
        return Err("Choose a trading session".into());
    }
    let roster = members(day)?;
    let mut missing = vec![];
    for stock in &roster {
        let code = &stock.code;
        if !std::path::Path::new(&format!("cache/{code}.json")).try_exists()?
            || !local(code)?
                .bars
                .iter()
                .any(|b| b.day == day && b.validate().is_ok())
        {
            missing.push(code);
        }
    }
    Ok(json!({"day":day,"roster":roster,"changes":compare(day)?,"missing":missing}))
}
/// Optional requests, one at a time. Check your data permissions before use.
pub fn collect(day: &str) -> Result<()> {
    let members: Vec<Member> = if day == "year" {
        serde_json::from_str(include_str!("../data/dow-2024.json"))?
    } else {
        members(day)?
    };
    let mut missing = vec![];
    for (i, stock) in members.into_iter().enumerate() {
        if i > 0 {
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
        println!("Requesting {}", stock.code);
        if let Err(err) = crate::yahoo::download(&stock.code) {
            eprintln!("Unavailable {}: {err}", stock.code);
            missing.push(stock.code);
        }
    }
    if !missing.is_empty() {
        return Err(format!("Check cache dates for {}", missing.join(", ")).into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roster() {
        for d in sessions() {
            assert_eq!(members(&d).unwrap().len(), 30);
        }
        assert!(codes(&members("2024-02-23").unwrap()).contains(&"WBA"));
        assert!(!codes(&members("2024-02-26").unwrap()).contains(&"WBA"));
    }
}
