//! Prediction diagnostic only. Training can include later dates.
use crate::{Result, yahoo::Bar};
use serde_json::{Value, json};
pub struct Card {
    pub day: String,
    pub read_from: usize,
    pub start: usize,
    pub end: usize,
    pub up_recently: bool,
    pub answer: bool,
    pub group: usize,
}
pub fn cards(bars: &[Bar]) -> Vec<Card> {
    let mut rows = vec![];
    for i in 3..bars.len().saturating_sub(2) {
        let up_recently = bars[i].close > bars[i - 3].close;
        let answer = bars[i + 2].close > bars[i].close;
        let group = 4 * rows.len() / (bars.len() - 5);
        rows.push(Card {
            day: bars[i].day.clone(),
            read_from: i - 3,
            start: i,
            end: i + 2,
            up_recently,
            answer,
            group,
        });
    }
    rows
}
#[derive(Default)]
pub struct Fold<'a> {
    pub test: Vec<&'a Card>,
    pub training: Vec<&'a Card>,
    pub purged: usize,
    pub embargoed: usize,
    pub leaked: usize,
}
impl Fold<'_> {
    pub fn counts(&self) -> Value {
        json!({"test":self.test.len(),"training":self.training.len(),"purged":self.purged,"embargoed":self.embargoed,"leaked":self.leaked})
    }
}
pub fn split<'a>(rows: &'a [Card], hidden: &[usize], gap: usize) -> Result<Fold<'a>> {
    let mut f = Fold {
        test: rows.iter().filter(|r| hidden.contains(&r.group)).collect(),
        ..Default::default()
    };
    for row in rows {
        if hidden.contains(&row.group) {
            continue;
        }
        if f.test
            .iter()
            .any(|t| row.start <= t.end && row.end >= t.start)
        {
            f.purged += 1;
        } else if f
            .test
            .iter()
            .any(|t| t.end < row.start && row.start <= t.end.saturating_add(gap))
        {
            f.embargoed += 1;
        } else if f
            .test
            .iter()
            .any(|t| row.read_from <= t.end && row.start >= t.start)
        {
            f.leaked += 1;
        } else {
            f.training.push(row);
        }
    }
    if f.training.is_empty() || f.test.is_empty() {
        return Err("Empty split".into());
    }
    Ok(f)
}
pub fn predict<'a>(rows: &'a [Card], groups: &[usize]) -> Result<Vec<(&'a str, bool)>> {
    let fold = split(rows, groups, 1)?;
    let mut guesses = vec![];
    for test in fold.test {
        let similar: Vec<_> = fold
            .training
            .iter()
            .copied()
            .filter(|r| r.up_recently == test.up_recently)
            .collect();
        let votes = if similar.is_empty() {
            &fold.training
        } else {
            &similar
        };
        let up = votes.iter().filter(|v| v.answer).count() * 2 > votes.len();
        guesses.push((test.day.as_str(), up == test.answer));
    }
    Ok(guesses)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_overlap() {
        let rows = cards(&crate::prices::practice().bars[..200]);
        assert_eq!(rows.len(), 195);
        for g in 0..4 {
            let f = split(&rows, &[g], 1).unwrap();
            for t in f.test {
                assert!(
                    f.training
                        .iter()
                        .all(|r| r.end < t.start || r.read_from > t.end)
                );
            }
        }
    }
}
