//! Compare publication instants, not just the dates printed on documents.
use crate::Result;
use chrono::DateTime;
pub const FILING: &str = "2024-07-30T16:03:22-04:00";
pub const CLOSE: &str = "2024-07-30T16:00:00-04:00";
pub const NEXT_OPEN: &str = "2024-07-31T09:30:00-04:00";

pub fn can_use(available_at: &str, decision: &str) -> Result<bool> {
    Ok(DateTime::parse_from_rfc3339(available_at)? <= DateTime::parse_from_rfc3339(decision)?)
}
pub fn gdp_at(decision: &str) -> Result<Option<f64>> {
    let releases = [
        ("2024-04-25T08:30:00-04:00", 1.6),
        ("2024-05-30T08:30:00-04:00", 1.3),
        ("2024-06-27T08:30:00-04:00", 1.4),
    ];
    let mut known = None;
    for (published, value) in releases {
        if can_use(published, decision)? {
            known = Some(value);
        }
    }
    Ok(known)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revisions() {
        assert_eq!(gdp_at("2024-05-30T12:29:59Z").unwrap(), Some(1.6));
        assert_eq!(gdp_at("2024-05-30T12:30:00Z").unwrap(), Some(1.3));
    }
    #[test]
    fn late() {
        assert!(!can_use(FILING, CLOSE).unwrap());
        assert!(can_use(FILING, NEXT_OPEN).unwrap());
    }
}
