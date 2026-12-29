# Backtest in Rust

**The Fintech Builder · Part 5** · [Series](https://www.youtube.com/playlist?list=PLRvR-iPybGDU) · [Python](https://github.com/IslamBaraka90/backtest-in-python) · [Node.js](https://github.com/IslamBaraka90/backtest-in-node) · [Backtesting guide](https://thefintechbuilder.com/articles/how-to-backtest-a-trading-strategy/)

You have $1,000 and want 100 shares at $10. Another buyer is ahead of you. If you raise your limit by two cents, can you end up with **fewer** shares? Try it before you scroll.

[Follow the movie chapter by chapter](GUIDE.md) for commands, checkpoints and small exercises, including what changes between the early snapshots and the final project.

### Run the whole project

Install [Git](https://git-scm.com/downloads) and a current stable [Rust toolchain](https://rustup.rs/). Tested with Rust 1.100.1. Cargo downloads the pinned dependencies on the first build. Use a native build toolchain for your operating system. On Windows, follow rustup’s C++ build tools prompt if shown.

```sh
git clone https://github.com/IslamBaraka90/backtest-in-rust.git
cd backtest-in-rust
cargo test --locked
cargo run -- book
cargo run -- book --limit 1002 --cash 100000
cargo run -- serve
```

Open [the viewer](http://127.0.0.1:4325/#book). Choose **Two prices**, set the limit to $10.02, and try 100174 cents. Add one cent. Click **Simulate order** each time. Stop the server with Ctrl+C. The viewer ships in [web](web) and needs no separate install. Run commands from the repository root. The default DEMO feed works offline after the initial build.

![The interactive Rust order book with the second price enabled](reference/book.jpg)

Forty shares are offered at $10.00. After the earlier buyer takes 25, only 15 remain. A second seller offers 85 at $10.02. The lower limit buys 15 shares for $150.05. The higher limit proposes all 100 for $1,001.75 including one five-cent fee. Our example rejects the entire proposal if you cannot cover it. A rejected order costs nothing. This policy is specific to this example. The daily replay below uses a separate one-share model. Candles cannot reveal your queue position.

### Build along from scratch

Keep the reference clone. In another parent directory run the commands below. The first run should print Hello, world!

```sh
rustc --version
cargo --version
cargo new backtest-in-rust
cd backtest-in-rust
cargo run
```

Copy **Cargo.toml** and **Cargo.lock** from the reference clone. In your new src directory, follow [step-01](https://github.com/IslamBaraka90/backtest-in-rust/tree/step-01/src). Create lib.rs and fill.rs and update main.rs. Run `cargo check` and `cargo test`. Each checkpoint includes the imports, main command and tests. Packages for later lessons can give unused dependency warnings early on.

In the reference clone, inspect a change or open an entire snapshot without changing your working files.

```sh
git diff step-01 step-02 -- src/main.rs
git show step-02:src/book.rs
git worktree add --detach ../lesson-02 step-02
```

| Tag | What to inspect | Try after `cargo run --` |
| --- | --- | --- |
| step-00 | [First Cargo project](https://github.com/IslamBaraka90/backtest-in-rust/tree/step-00) | Run `cargo run` |
| step-01 | [First buyer in line](src/fill.rs) | `receipt --ahead 25` |
| step-02 | [Two offers and one fee](src/book.rs) | `book --limit 1002 --cash 100174` |
| step-03 | [Optional Yahoo Finance adapter](src/yahoo.rs) | `fetch MSFT` |
| step-04 | [Synthetic tape and session checks](src/prices.rs) | `prices` |
| step-05 | [Historical roster and gaps](src/universe.rs) | `companies 2024-01-02` and `coverage 2024-01-02` |
| step-06 | [Filing timestamps and GDP revisions](src/available.rs) | `clock` |
| step-07 | [Yesterday’s plan](src/signal.rs) | `signal` |
| step-08 | [Cash, shares and a purchase-day test](src/account.rs) | `account` |
| step-09 | [Peak, drawdown and holding](src/score.rs) | `score` |
| step-10 | [Rolling and expanding histories](src/windows.rs) | `windows` |
| step-11 | [One wallet over seven blocks](src/walk.rs) | `walk` |
| step-12 | [Hidden answers, purge and embargo](src/folds.rs) | `folds` |
| step-13 | [Six test pairs](src/combinations.rs) | `pairs` |
| step-14 | [Four multiple-testing procedures](src/adjust.rs) | `shortlist` |
| step-15 | [Block resampling](src/search.rs) | `search` |
| step-16 | [Lock a fixed rule](src/lock.rs) | `lock` then `reveal` |
| step-17 | [Part 2’s coin experiment](src/coins.rs) | `coins` |
| step-18 | [Development report](src/report.rs) | `report` |
| step-19 | [Local viewer](src/server.rs) | `serve` |
| step-20 | [Check the three implementations](src/verify.rs) | `verify` |

### The sealed test

```sh
cargo run -- walk
cargo run -- search
cargo run -- lock
cargo run -- reveal
cargo run -- verify
```

The first 200 sessions include 60 warm-up and training sessions. The next 140 mornings compare four fixed settings and two refitting methods. We commit to choosing from the four fixed settings for the final test. The rolling account finishes practice at $999.88. The strongest fixed rule earns $5.29 in practice. In 442 of 999 centered resamples, the best of the six entries matches or beats that gain. That gives little reason for confidence.

The lock records the 10-day setting, costs and practice fingerprint under reports/. Reveal checks it again before starting a fresh $1,000 account for 52 mornings. The locked rule ends at $997.10 after eight fees. Holding ends at $997.99. Idle cash stays at $1,000. Rerunning a known test does not make it fresh. Anyone with access to the files can change the lock. It is a learning aid.

The [fixtures](reference) contain only invented data from [Part 3](https://github.com/IslamBaraka90/backtest-in-node/tree/c63f86c708ad9ffb585c321dfe36bb80b84f45ce) and [Part 4](https://github.com/IslamBaraka90/backtest-in-python/tree/94b67a54ed4bb375f6de53963981190c7a3af3d7). The verifier compares both complete reports, including each order, account row, search output and baseline. Cents must be exact. Noninteger values allow 1e-10 absolute rounding error. The two-level order is new in Rust and has its own boundary tests.

### What the demo leaves out

- Read [sources, assumptions and data limitations](data/README.md). The optional Yahoo Finance adapter is unofficial. Check permissions, keep cache files private and budget for licensed data with historical membership, corrections, delistings and corporate actions in production. If a request fails, use DEMO explicitly.
- The roster exercise covers 33 different codes and 30 members at a time. A clean clone has **30 missing** on January 2. After fetching only MSFT it has **29 missing**. The price replay trades one symbol. It is not a portfolio of the index.
- To use your own cached MSFT feed, append `MSFT` to `prices`, `signal`, `account`, `walk`, `lock` and `reveal`, or choose MSFT in the viewer. An incomplete year or reported split stops the replay. The daily exercise uses a two-cent half-spread, one cent of slippage and five cents per fill. It excludes dividends, financing, taxes and the effect your order could have on the market.
- The folds teach leakage checks. They can train on later dates and are unsuitable as a live trading simulation. The coin game has separate rules. The examples supply no investment advice and place no real orders.

If you get stuck, share the checkpoint, command and first error, with personal paths and credentials removed.
