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
    let feed = || prices::prices(args.get(1).map_or("DEMO", String::as_str));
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

        "book" => {
            let r = book::book(num(&args, "--limit", 1000)?, num(&args, "--cash", 100000)?);
            println!(
                "Limit      {}\nWallet     {}",
                usd(r.limit.into()),
                usd(r.cash)
            );
            for (n, p) in r.proposed {
                println!("Plan       {n} at {}", usd(p.into()));
            }
            println!("Bill       {}", usd(r.bill));
            if r.short > 0 {
                println!("Rejected   Short by {}", usd(r.short));
            }
            println!(
                "Filled     {}\nCancelled  {}\nFee        {}\nPaid       {}\nCash left  {}",
                r.filled,
                r.cancelled,
                usd(r.charged),
                usd(r.paid),
                usd(r.cash_left)
            );
        }
        "fetch" => {
            let f = yahoo::download(args.get(1).ok_or("Try fetch MSFT")?)?;
            println!(
                "{}  •  {} daily sessions  •  USD\n{} dividend events  •  {} splits\nSaved to cache/{}.json",
                f.symbol,
                f.bars.len(),
                f.dividends,
                f.splits,
                f.symbol
            );
        }
        "prices" => {
            let f = prices::prices(args.get(1).map_or("DEMO", String::as_str))?;
            println!(
                "{} • {} • {} sessions from {} to {}",
                f.symbol,
                f.source,
                f.bars.len(),
                f.bars[0].day,
                f.bars[251].day
            );
        }
        "collect" => {
            let day = args
                .get(1)
                .ok_or("Specify a 2024 date or year to request all 33 codes")?;
            universe::collect(day)?;
        }
        "companies" | "coverage" => {
            let day = args.get(1).map_or("2024-01-02", String::as_str);
            let stocks = universe::members(day)?;
            println!("{} members on {day}", stocks.len());
            if command == "companies" {
                for group in stocks.chunks(6) {
                    println!(
                        "{}",
                        group
                            .iter()
                            .map(|s| format!("{:5}", s.code))
                            .collect::<Vec<_>>()
                            .join(" ")
                    );
                }
                let changes = universe::compare(day)?;
                println!(
                    "Omitted   {}\nToo early {}",
                    changes["omitted"], changes["premature"]
                );
            } else {
                let c = universe::coverage(day)?;
                println!("{} missing prices", c["missing"].as_array().unwrap().len());
            }
        }
        "clock" => {
            use available::*;
            println!(
                "Filing     {FILING}\nBy close   {}\nNext open  {}",
                can_use(FILING, CLOSE)?,
                can_use(FILING, NEXT_OPEN)?
            );
            for d in ["2024-05-01", "2024-05-31", "2024-06-30"] {
                println!("{d} GDP  {}%", gdp_at(&format!("{d}T16:00:00Z"))?.unwrap());
            }
        }
        "signal" => {
            let f = feed()?;
            let bars = &f.bars[..8];
            let orders = signal::plans(bars, 5)?;
            println!("Morning       Decision    Target     Open");
            for (b, plan) in bars.iter().zip(orders) {
                let date = plan.as_ref().map_or("—", |p| p.decided.as_str());
                let target = plan
                    .as_ref()
                    .and_then(|p| p.target)
                    .map_or("—".into(), |t| t.to_string());
                println!(
                    "{}    {date:10}    {target}    {}",
                    b.day,
                    usd(prices::cents(b.open))
                );
            }
        }
        "account" => {
            let f = feed()?;
            let bars = &f.bars[..200];
            let orders = signal::plans(bars, 5)?;
            let rows = account::replay(bars, &orders, fill::COSTS)?;
            println!("Day           Fill       Cash     Shares   Equity");
            for r in &rows[4..10] {
                let at = r.trade.as_ref().map_or("—".into(), |t| usd(t.price));
                println!(
                    "{}   {:8}   {:8}    {}    {}",
                    r.day,
                    at,
                    usd(r.cash),
                    r.shares,
                    usd(r.equity)
                );
            }
        }
        "score" => {
            let f = feed()?;
            let bars = &f.bars[..200];
            let orders = signal::plans(bars, 5)?;
            let active = account::replay(&bars[60..], &orders[60..], fill::COSTS)?;
            let passive = score::hold(&bars[60..], &bars[59].day)?;
            println!("Price only  •  140 sessions");
            for (name, l) in [("SMA 5", active), ("Hold ", passive)] {
                let s = score::score(&l)?;
                println!(
                    "{name}   {}   {} fills   {} fees   {:.2}% drawdown",
                    usd(s.ending),
                    s.trades,
                    usd(s.fees),
                    s.maximum_drawdown * 100.
                );
            }
            println!("Cash    {}", usd(account::INITIAL_CASH));
        }
        "windows" => {
            let f = feed()?;
            for (label, mode) in [
                ("rolling", windows::Mode::Rolling),
                ("expanding", windows::Mode::Expanding),
            ] {
                let start = windows::training_start(100, mode);
                let ranked = windows::rank(&f.bars[..100], mode)?;
                println!(
                    "{label}   {} .. {}\nWinner    SMA {}   {}",
                    f.bars[start].day,
                    f.bars[99].day,
                    ranked[0].window,
                    usd(ranked[0].ending)
                );
            }
        }
        "walk" => {
            let f = feed()?;
            for (name, m) in [
                ("rolling", windows::Mode::Rolling),
                ("expanding", windows::Mode::Expanding),
            ] {
                let w = walk::walk(&f.bars[..200], m)?;
                let winners = w
                    .fits
                    .iter()
                    .map(|r| r.winner.to_string())
                    .collect::<Vec<_>>();
                println!(
                    "{name}   {} blocks   {} mornings\nSettings   {}\nEnding     {}",
                    w.fits.len(),
                    w.ledger.len(),
                    winners.join("  "),
                    usd(score::score(&w.ledger)?.ending)
                );
            }
        }
        "folds" => {
            let f = feed()?;
            let rows = folds::cards(&f.bars[..200]);
            println!("         Test  Train  Purge  Gap  Leaks");
            for i in 0..4 {
                let x = folds::split(&rows, &[i], 1)?;
                println!(
                    "Fold {}    {:2}    {:3}     {}     {}    {}",
                    i + 1,
                    x.test.len(),
                    x.training.len(),
                    x.purged,
                    x.embargoed,
                    x.leaked
                );
            }
        }
        "pairs" => {
            let f = feed()?;
            let rows = folds::cards(&f.bars[..200]);
            for (i, r) in combinations::combinations(&rows)?.iter().enumerate() {
                println!("Path {}   {} of {} correct", i + 1, r.correct, r.size);
            }
        }
        "shortlist" => {
            let r = adjust::adjust(&[0.003, 0.021, 0.026, 0.044, 0.17], 0.05)?;
            for method in ["Bonferroni", "Holm", "BH", "BY"] {
                let letters = r[method]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|n| ((b'A' + n.as_u64().unwrap() as u8) as char).to_string())
                    .collect::<Vec<_>>();
                println!("{method:12} {}", letters.join("  "));
            }
        }
        "search" => {
            let f = feed()?;
            let result = search::reality(&search::contest(&f.bars[..200])?)?;
            for e in result["trials"].as_array().unwrap() {
                println!(
                    "{:10} {:>7}   p = {:.3}",
                    e["name"].as_str().unwrap(),
                    usd(e["cents"].as_i64().unwrap()),
                    e["p"].as_f64().unwrap()
                );
            }
            println!(
                "Search    {} of {}   p = {}",
                result["wins"], result["draws"], result["searchP"]
            );
        }
        "lock" | "reveal" => {
            let f = feed()?;
            let path = format!("reports/{}-plan.json", f.symbol);
            if command == "lock" {
                let plan = lock::lock(&f.symbol, &f.bars[..200])?;
                yahoo::write_json(&path, &plan)?;
                println!(
                    "Locked     SMA {}\nThrough    {}\nSaved      {path}",
                    plan["window"],
                    plan["through"].as_str().unwrap()
                );
            } else {
                let plan = std::fs::read(&path).map_err(|_| "Run lock for this symbol first")?;
                let result = lock::reveal(&f, &serde_json::from_slice(&plan)?)?;
                println!("52 fresh sessions   •   price only");
                for (title, key) in [("Rule", "stats"), ("Hold", "hold")] {
                    let s = &result[key];
                    println!(
                        "{title}   {}   {} fills   {} fees",
                        usd(s["ending"].as_i64().unwrap()),
                        s["trades"],
                        usd(s["fees"].as_i64().unwrap())
                    );
                }
                yahoo::write_json(&format!("reports/{}-final.json", f.symbol), &result)?;
            }
        }
        "coins" => {
            let (_, window, leaked, walk) = coins::coin_replay(33386);
            let [loss, flat, gain] = coins::futures(33386);
            println!(
                "Path 33386    hindsight SMA {window}\nHindsight     {leaked:.2}\nWalk          {walk:.2}\nReversals     {} of 65536\n\n512 endings   {loss} losses   {flat} flat   {gain} gains",
                coins::count_reversals()
            );
        }
        "report" => {
            let symbol = args.get(1).map_or("DEMO", String::as_str);
            let data = report::report(symbol, None)?;
            let path = format!("reports/{symbol}-practice.json");
            yahoo::write_json(&path, &data)?;
            println!("Saved {path}   •   200 practice sessions");
        }
        "serve" => server::serve()?,
        "verify" => {
            let (past, walk, last) = verify::verify()?;
            println!(
                "Part 3 Node.js  =  Part 4 Python  =  Part 5 Rust\nOK   Original receipt\nOK   {past} practice candles\nOK   {walk} walk-forward rows\nOK   {last} final sessions and baseline\nAll cash and fees match to the cent."
            );
        }

        "help" | "-h" | "--help" => println!(
            "Backtest in Rust • educational simulation\ncargo run -- receipt [--available 40 --ahead 25] | book [--limit 1002 --cash 100000] | fetch MSFT | prices [DEMO|MSFT] | collect DAY | companies DAY | coverage DAY | clock | signal | account | score | windows | walk | folds | pairs | shortlist | search | lock | reveal | coins | report | serve | verify"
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
