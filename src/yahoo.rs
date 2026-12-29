//! Optional, unofficial Yahoo Finance chart adapter. Raw data stays in cache/.
use crate::Result;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::Value;
use std::{fs, path::Path, time::Duration};

fn number<S: Serializer>(v: &f64, s: S) -> std::result::Result<S::Ok, S::Error> {
    // Match the compact cross-language practice series (100 instead of 100.0).
    if v.fract() == 0.0 {
        s.serialize_i64(*v as i64)
    } else {
        s.serialize_f64(*v)
    }
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Bar {
    pub day: String,
    #[serde(serialize_with = "number")]
    pub open: f64,
    #[serde(serialize_with = "number")]
    pub high: f64,
    #[serde(serialize_with = "number")]
    pub low: f64,
    #[serde(serialize_with = "number")]
    pub close: f64,
    pub volume: u64,
}
impl Bar {
    pub fn validate(&self) -> Result<()> {
        let day = self.day.parse::<NaiveDate>()?;
        if !self.day.starts_with("2024-") || day.to_string() != self.day {
            return Err("Expected a 2024 date".into());
        }
        for price in [self.open, self.high, self.low, self.close] {
            if !price.is_finite() || !(0.01..=1e8).contains(&price) {
                return Err("Price out of range".into());
            }
        }
        if self.high < self.open.max(self.close)
            || self.low > self.open.min(self.close)
            || self.volume >= (1 << 53)
        {
            return Err("Invalid candle".into());
        }
        Ok(())
    }
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Feed {
    pub source: String,
    pub symbol: String,
    pub currency: String,
    pub fetched_at: Option<String>,
    pub splits: usize,
    pub dividends: usize,
    pub bars: Vec<Bar>,
}
pub fn check_code(symbol: &str) -> Result<()> {
    if !(1..=5).contains(&symbol.len())
        || !symbol.bytes().all(|b| b.is_ascii_uppercase())
        || symbol == "DEMO"
    {
        return Err("Use a code such as MSFT".into());
    }
    Ok(())
}
fn events(row: &Value, kind: &str) -> Result<usize> {
    match row.get("events").and_then(|e| e.get(kind)) {
        None => Ok(0),
        Some(items) => Ok(items.as_object().ok_or("Invalid event data")?.len()),
    }
}
fn parse(symbol: &str, body: &str) -> Result<Feed> {
    let response: Value = serde_json::from_str(body)?;
    let row = &response["chart"]["result"][0];
    let meta = &row["meta"];
    if meta["symbol"] != symbol
        || meta["currency"] != "USD"
        || meta["exchangeTimezoneName"] != "America/New_York"
        || meta["instrumentType"] != "EQUITY"
    {
        return Err("Unexpected ticker, market or currency".into());
    }
    let splits = events(row, "splits")?;
    let dividends = events(row, "dividends")?;
    let quote = &row["indicators"]["quote"][0];
    let stamps = row["timestamp"].as_array().ok_or("Missing timestamps")?;
    if stamps.is_empty() {
        return Err("No prices".into());
    }
    let mut bars: Vec<Bar> = Vec::new();
    for (i, t) in stamps.iter().enumerate() {
        // Regular US equity sessions begin on the same UTC and New York date.
        let stamp = DateTime::<Utc>::from_timestamp(t.as_i64().ok_or("Missing time")?, 0)
            .ok_or("Bad time")?;
        let day = stamp.date_naive().to_string();
        let price = |k: &str| quote[k][i].as_f64().ok_or("Missing daily price");
        let bar = Bar {
            day,
            open: price("open")?,
            high: price("high")?,
            low: price("low")?,
            close: price("close")?,
            volume: quote["volume"][i].as_u64().ok_or("Missing volume")?,
        };
        bar.validate()?;
        if bars.last().is_some_and(|last| last.day >= bar.day) {
            return Err("Duplicate or unordered date".into());
        }
        bars.push(bar);
    }
    Ok(Feed {
        source: "Yahoo Finance".into(),
        symbol: symbol.into(),
        currency: "USD".into(),
        fetched_at: Some(Utc::now().to_rfc3339()),
        splits,
        dividends,
        bars,
    })
}
pub fn download(symbol: &str) -> Result<Feed> {
    check_code(symbol)?;
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{symbol}?period1=1704067200&period2=1735689600&interval=1d&events=div%2Csplits"
    );
    let body = ureq::get(&url)
        .header(
            "User-Agent",
            "Mozilla/5.0 (educational backtesting example)",
        )
        .config()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .call()?
        .body_mut()
        .read_to_string()?;
    let feed = parse(symbol, &body)?;
    write_json(&format!("cache/{symbol}.json"), &feed)?;
    Ok(feed)
}
pub fn write_json(path: &str, data: &impl Serialize) -> Result<()> {
    let path = Path::new(path);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, serde_json::to_vec_pretty(data)?)?;
    fs::rename(tmp, path)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_bad_code() {
        for s in ["DEMO", "../../", "A1", "a", ""] {
            assert!(check_code(s).is_err());
        }
    }
    #[test]
    fn refuse_missing_feed() {
        assert!(parse("MSFT", r#"{"chart":{"result":[]}}"#).is_err());
    }
}
