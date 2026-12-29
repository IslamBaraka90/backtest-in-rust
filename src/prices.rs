//! Keep the synthetic tape separate from the explicitly downloaded tape.
use crate::{
    Result,
    yahoo::{Bar, Feed, check_code},
};
use chrono::{Datelike, NaiveDate};
use std::fs;

pub fn sessions() -> Vec<String> {
    let closed = [
        "01-01", "01-15", "02-19", "03-29", "05-27", "06-19", "07-04", "09-02", "11-28", "12-25",
    ];
    NaiveDate::from_ymd_opt(2024, 1, 1)
        .unwrap()
        .iter_days()
        .take(366)
        .filter(|d| d.weekday().number_from_monday() <= 5)
        .map(|d| d.to_string())
        .filter(|s| !closed.contains(&&s[5..]))
        .collect()
}
pub fn cents(price: f64) -> i64 {
    (price * 100.0).round() as i64
}
pub fn draw(seed: &mut u32) -> f64 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    f64::from(*seed) / 4294967296.0
}
pub fn practice() -> Feed {
    let mut seed = 33386;
    let mut next = || draw(&mut seed);
    let mut bars = vec![];
    let mut last = 100.0;
    for day in sessions() {
        let open = cents(last + next() - 0.5) as f64 / 100.;
        let close = cents(open + 4. * (next() - 0.5)) as f64 / 100.;
        let high = cents(open.max(close) + next()) as f64 / 100.;
        let low = cents(open.min(close) - next()) as f64 / 100.;
        let volume = 1000 + (9000. * next()) as u64;
        bars.push(Bar {
            day,
            open,
            high,
            low,
            close,
            volume,
        });
        last = close;
    }
    Feed {
        symbol: "DEMO".into(),
        source: "Synthetic".into(),
        currency: "USD".into(),
        fetched_at: None,
        splits: 0,
        dividends: 0,
        bars,
    }
}
pub fn local(symbol: &str) -> Result<Feed> {
    check_code(symbol)?;
    let feed: Feed = serde_json::from_slice(&fs::read(format!("cache/{symbol}.json"))?)?;
    if feed.symbol != symbol
        || feed.source != "Yahoo Finance"
        || feed.currency != "USD"
        || feed.fetched_at.is_none()
    {
        return Err("Wrong cache file".into());
    }
    Ok(feed)
}
pub fn checked(feed: Feed) -> Result<Feed> {
    if feed.splits != 0 {
        return Err("Review the split history first".into());
    }
    let days = sessions();
    if feed.bars.len() != days.len() {
        return Err("Expected all 252 sessions".into());
    }
    for (bar, day) in feed.bars.iter().zip(days) {
        if bar.day != day {
            return Err(format!("Missing or misplaced session {day}").into());
        }
        bar.validate()?;
    }
    Ok(feed)
}
pub fn prices(symbol: &str) -> Result<Feed> {
    checked(if symbol == "DEMO" {
        practice()
    } else {
        local(symbol)?
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar() {
        let d = sessions();
        assert_eq!(d.len(), 252);
        assert_eq!(d[199], "2024-10-16");
        assert!(checked(practice()).is_ok());
    }
    #[test]
    fn stop_before_replay() {
        let mut f = practice();
        f.bars.swap(0, 1);
        assert!(checked(f).is_err());
        let mut f = practice();
        f.splits = 1;
        assert!(checked(f).is_err());
    }
}
