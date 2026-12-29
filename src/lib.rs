pub mod account;
pub mod adjust;
pub mod available;
pub mod book;
pub mod coins;
pub mod combinations;
pub mod fill;
pub mod folds;
pub mod lock;
pub mod prices;
pub mod report;
pub mod score;
pub mod search;
pub mod server;
pub mod signal;
pub mod universe;
pub mod verify;
pub mod walk;
pub mod windows;
pub mod yahoo;
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub fn usd(cents: i64) -> String {
    let absolute = cents.unsigned_abs();
    let mut dollars = (absolute / 100).to_string();
    let mut i = dollars.len();
    while i > 3 {
        i -= 3;
        dollars.insert(i, ',');
    }
    let prefix = if cents < 0 { "-$" } else { "$" };
    format!("{prefix}{dollars}.{:02}", absolute % 100)
}
