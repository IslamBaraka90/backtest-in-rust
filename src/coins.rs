//! A separate toy game from Part 2. Full wallet, open to open, 0.1% per switch.
fn moves(code: u16, count: usize) -> impl Iterator<Item = f64> {
    (0..count)
        .rev()
        .map(move |bit| if (code >> bit) & 1 == 1 { 1.0 } else { -1.0 })
}
fn run(
    prices: &[f64],
    start: usize,
    end: usize,
    window: usize,
    mut value: f64,
    mut held: bool,
) -> (f64, bool) {
    for t in start..end {
        let known = &prices[t - window..t];
        let want = known[window - 1] > known.iter().sum::<f64>() / window as f64;
        if held != want {
            value *= 0.999;
        }
        if want {
            value *= prices[t + 1] / prices[t];
        }
        held = want;
    }
    (value, held)
}
const START: f64 = 10000.;
const EPS: f64 = 1e-8;
fn winner(prices: &[f64], start: usize, end: usize) -> (usize, f64) {
    let mut best = (0, f64::NEG_INFINITY);
    for window in 2..=4 {
        let (value, _) = run(prices, start, end, window, START, false);
        if value > best.1 + EPS {
            best = (window, value);
        }
    }
    best
}
pub fn coin_replay(code: u16) -> (Vec<f64>, usize, f64, f64) {
    let mut prices = vec![100.];
    for step in moves(code, 16) {
        prices.push(prices.last().unwrap() + step);
    }
    let (window, leaked) = winner(&prices, 8, 16);
    let (mut value, mut held) = (START, false);
    for start in [8, 12] {
        let (pick, _) = winner(&prices, start - 4, start - 1);
        (value, held) = run(&prices, start, start + 4, pick, value, held);
    }
    (prices, window, leaked, value)
}
pub fn count_reversals() -> usize {
    (0..=u16::MAX)
        .filter(|&code| {
            let (_, _, leaked, walk) = coin_replay(code);
            leaked > START + EPS && walk < START - EPS
        })
        .count()
}
pub fn futures(code: u16) -> [usize; 3] {
    let (history, window, _, _) = coin_replay(code);
    let mut counts = [0; 3];
    for i in 0..512 {
        let mut prices = history.clone();
        for step in moves(i, 9) {
            prices.push(prices.last().unwrap() + step);
        }
        let (value, _) = run(&prices, 17, 25, window, START, false);
        let index = if (value - START).abs() < EPS {
            1
        } else if value < START {
            0
        } else {
            2
        };
        counts[index] += 1;
    }
    counts
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fresh_endings() {
        assert_eq!(futures(33386), [305, 52, 155]);
    }
    #[test]
    fn all_paths() {
        assert_eq!(count_reversals(), 2960);
    }
}
