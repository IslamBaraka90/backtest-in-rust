# A keyboard beside the movie

Use the current [project](https://github.com/IslamBaraka90/backtest-in-rust) for the same command output you see on screen. A tag such as `step-08` is a saved stage of the build. The tag lets you see how the project looked before we added later lessons. All commands below run from the project’s root directory unless indicated.

## 00:00 · Write down a prediction

Put $1,000 in an imaginary wallet. You want 100 shares. The first seller offers 40 at $10.00. A buyer ahead of you gets 25. A second seller offers 85 at $10.02. A ticket costs five cents **once** if you trade. What happens if your price limit rises from $10.00 to $10.02?

The program checks whether it can afford the whole proposed purchase before charging anything. Real venues, order types and broker checks can behave differently. This is an educational simulation with invented orders. It gives no investment advice and has no way to send orders.

## 01:03 · Two folders keep the lesson simple

Install [Git](https://git-scm.com/downloads) and [Rust](https://rustup.rs/). Use a terminal such as PowerShell. Get a working copy first.

```sh
git clone https://github.com/IslamBaraka90/backtest-in-rust.git
cd backtest-in-rust
rustc --version
cargo --version
cargo test --locked
```

The first build downloads the dependencies and compiles them. The native build tools can take a few minutes. Keep this reference copy open. To write your own version, open a second terminal in **a different, empty parent folder**.

```sh
cargo new backtest-in-rust
cd backtest-in-rust
cargo run
```

The second terminal should print **Hello, world!**. Copy Cargo.toml, Cargo.lock and .gitignore from the reference into the new project. The final manifest contains dependencies used by later lessons. If Cargo warns about an unused package early on, check whether you have reached its lesson yet. An actual error usually starts with the word error and includes a file and line.

To find the complete files behind the cuts, run these in the reference terminal.

```sh
git tag --list
git show step-01:src/lib.rs
git show step-01:src/fill.rs
git show step-01:src/main.rs
git diff step-01 step-02 -- src/main.rs
```

Each snapshot includes working imports and tests. To see any one without disturbing your edits, run `git worktree add --detach ../lesson-08 step-08` in the reference clone, then open the new lesson-08 directory. Choose a fresh folder name for each worktree.

## 02:25 · Charge only for a fill

```sh
cargo check
cargo run -- receipt
cargo run -- receipt --ahead 25
cargo run -- receipt --ahead 40
cargo run -- receipt --ahead 50
```

The first `--` forwards what follows to our program. Start with 40 available. Subtract the earlier buyers first. Stop at zero. The last two commands should both charge **zero**, even though one of them asks for more shares than exist.

## 03:55 · Two prices and one ticket

```sh
cargo run -- book
cargo run -- book --limit 1002 --cash 100000
```

All inputs are whole cents. The first command keeps the cap at $10.00. In the second, 15 shares at $10.00 plus 85 at $10.02 cost $1,001.70. The ticket adds five cents. Under this particular policy a $1,000 wallet keeps every dollar and receives zero shares. Notice the difference between a proposed bill and money actually paid.

## 06:10 · Separate downloaded prices from practice prices

```sh
cargo run -- prices
cargo run -- fetch MSFT
cargo run -- prices MSFT
```

Only the middle command contacts the provider. Skip the last two commands if you prefer to stay offline. DEMO always means the invented series. If fetching fails, inspect the message and the existing cache timestamp. A failed request does not switch MSFT to fake prices. The unofficial feed can change or stop working. See [sources and limitations](data/README.md) for the calendar, splits, revisions and data rights.

## 07:36 · Keep the missing companies visible

```sh
cargo run -- companies 2024-01-02
cargo run -- coverage 2024-01-02
cargo run -- companies 2024-12-31
```

Both rosters have 30 companies. Choosing the December list in January would drop DOW, INTC and WBA too soon and add AMZN, NVDA and SHW too early. On a clean clone, all 30 prices are missing. With only MSFT downloaded, 29 are missing. A ticker leaving an index does not tell us it stopped trading.

## 08:33 · Was the news available?

```sh
cargo run -- clock
```

Compare the 4 PM decision with the 4:03:22 PM filing. Try moving the decision just before and after a release in the tests in src/available.rs. Ask which copy of the growth estimate was public on May 1.

## 09:21 · Yesterday’s idea, tomorrow’s order

```sh
cargo run -- signal
```

No decision yet is `None`. A deliberate instruction to hold zero shares is `Some(0)`. On January 8 the five-day signal is ready after the close. On January 9 the open is $103.63. If the prior close equals the average exactly, we stay in cash.

## 11:12 · Follow every cent

```sh
cargo run -- account
cargo test january_ninth
cargo test
```

An opening price of $103.63 becomes a $103.66 fill. With the fee you spend $103.71, leaving $896.29. The share closes at $102.09. Together they are worth **$998.38**. Change the expected amount by a penny in your own copy, run the test, read the two values, then restore the correct expectation.

## 12:39 · Keep one account when the rule changes

```sh
cargo run -- score
cargo run -- windows
cargo run -- walk
```

The fixed five-day example and the rolling refit are two experiments. They end at different balances. The earliest window checkpoint uses the first 80 sessions, through April 25. The film runs the completed command on the first 100, through May 23. Use the final checkout to reproduce that date. Both versions keep 40 recent mornings for the rolling sample. On August 21 the chosen rule changes from five days to three. Since both want one share, the account makes no trade.

## 14:24 · Separate the answers

```sh
cargo run -- folds
cargo run -- pairs
```

Look at Fold 2. Four labels overlap a hidden answer. One more date sits inside a waiting period. Two still read a hidden price. Each of the three diagnostic routes uses the same 195 dates once. That gives you 585 guesses on 195 shared dates.

## 16:03 · Compare the selection rules

```sh
cargo run -- shortlist
```

Start with five invented probabilities. Bonferroni, Holm and BY keep only A in this demonstration. BH keeps A, B and C. Choose the method and the family of tests in advance.

## 16:58 · Repeat the whole search

```sh
cargo run -- search
```

The six entries share the same sample of dates on every rerun. The best observed total is $5.29. Across the 999 centered reruns, 442 match or exceed it. A p-value of 0.443 provides little evidence of an advantage in this exercise.

## 18:04 · Commit before looking

```sh
cargo run -- lock
cargo run -- coins
```

Inspect reports/DEMO-plan.json. The last development day is October 16. Only the four fixed rules can win this selection. The coin experiment is separate and starts each wallet at $10,000. Its hindsight winner and timely choices can disagree even when every move comes from a coin.

## 19:04 · Open the envelope

```sh
cargo run -- serve
```

Open [Holdout](http://127.0.0.1:4325/#holdout) and lock the rule. Write down your prediction before opening the envelope. Keep the server running. In a second terminal at the same project root, run the following.

```sh
cargo run -- reveal
cargo run -- verify
```

The first command reads the file saved by `lock`. The interactive viewer holds its own selection in memory. Both use the same Rust functions. The second command checks the original receipt, the practice histories and the 52 final sessions against both saved implementations. The historical fixtures are synthetic. Agreement does not establish that a strategy is profitable.

## 20:30 · Change one digit

```sh
cargo run -- book --limit 1002 --cash 100174
cargo run -- book --limit 1002 --cash 100175
```

Change just that last digit in [Two prices](http://127.0.0.1:4325/#book). Then try the lower price limit with 15004 and 15005 cents. Does the same boundary still hold? Stop the server with Ctrl+C when finished.

For Part 6, suggest one case with an input and the exact receipt you would expect. Omit account details, personal paths and credentials.
