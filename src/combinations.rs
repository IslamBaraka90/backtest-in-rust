use crate::{
    Result,
    folds::{Card, predict},
};
use serde::Serialize;
#[derive(Serialize)]
pub struct Route {
    pub pairs: [[usize; 2]; 2],
    pub size: usize,
    pub correct: usize,
}
pub fn combinations(rows: &[Card]) -> Result<Vec<Route>> {
    let rounds = [[[0, 1], [2, 3]], [[0, 2], [1, 3]], [[0, 3], [1, 2]]];
    if rows.windows(2).any(|x| x[0].day >= x[1].day) {
        return Err("Expected unique, ordered dates".into());
    }
    let mut results = vec![];
    for pairs in rounds {
        let mut path = vec![];
        for pair in pairs {
            path.extend(predict(rows, &pair)?);
        }
        path.sort_by_key(|p| p.0);
        if !path
            .iter()
            .map(|p| p.0)
            .eq(rows.iter().map(|r| r.day.as_str()))
        {
            return Err("Use each date exactly once".into());
        }
        results.push(Route {
            pairs,
            size: path.len(),
            correct: path.iter().filter(|p| p.1).count(),
        });
    }
    Ok(results)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_six_pairs() {
        let rows = crate::folds::cards(&crate::prices::practice().bars[..200]);
        let results = combinations(&rows).unwrap();
        assert_eq!(
            results.iter().map(|r| r.correct).collect::<Vec<_>>(),
            [95, 104, 100]
        );
    }
}
