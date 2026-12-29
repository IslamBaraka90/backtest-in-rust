use backtest_in_rust::*;
fn num(args: &[String], flag: &str, fallback: u32) -> Result<u32> {
    match args.iter().position(|s| s == flag) {
        None => Ok(fallback),
        Some(i) => Ok(args.get(i + 1).ok_or("Missing argument")?.parse()?),
    }
}
fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("help");
    match command {
        "receipt" => {
            let r = fill::receipt(num(&args, "--available", 40)?, num(&args, "--ahead", 0)?);
            println!(
                "Requested  {}\nFilled     {}\nCancelled  {}\nFee        {}\nPaid       {}",
                r.requested,
                r.filled,
                r.cancelled,
                usd(r.charged),
                usd(-r.cash_change)
            );
        }

        "help" | "-h" | "--help" => println!(
            "Backtest in Rust • educational simulation\ncargo run -- receipt [--available 40 --ahead 25]"
        ),
        _ => return Err("Unknown command. Run cargo run -- help".into()),
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1)
    }
}
