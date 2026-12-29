# The historical roster

The complete 2024 Dow Jones Industrial Average roster has 33 distinct codes and 30 concurrent members. Each row shows membership during the exercise only. January 1 and the next January 1 bound the file. They do not claim that long-standing members actually joined or left on those dates. The start is inclusive. The end is exclusive.

The [January holdings of the tracking trust](https://www.sec.gov/Archives/edgar/data/1041130/000175272424066134/NPORT_J906_60882881_0124.htm) provide a cross-check for the opening list. The two dated changes are from the index provider.

- [February 26 change](https://press.spglobal.com/2024-02-20-Amazon-com-Set-to-Join-Dow-Jones-Industrial-Average-Uber-to-Join-Dow-Jones-Transportation-Average) — WBA out, AMZN in.
- [November 8 change](https://press.spglobal.com/2024-11-01-NVIDIA-and-Sherwin-Williams-Set-to-Join-Dow-Jones-Industrial-Average-Vistra-to-Join-Dow-Jones-Utility-Average) — INTC and DOW out, NVDA and SHW in.

A stock can trade after leaving an index. Walgreens left this list in February 2024. Trading in its common stock on Nasdaq ended before the August 28, 2025 open following the acquisition. [Merger filing, item 3.01](https://www.sec.gov/Archives/edgar/data/1618921/000119312525190603/d87240d8k.htm)

The JSON is a teaching reconstruction. It cannot establish which corrections an investor actually saw at any earlier date. A production system also needs versioned company identifiers, announcement timestamps, symbol changes, adjustment history and final shareholder payments. A missing candle is an unresolved data problem.

## Prices and permissions

The [Rust adapter](../src/yahoo.rs) reads Yahoo Finance’s unofficial chart feed directly. It has no affiliation with Yahoo. This exercise is for education and personal research. Check the terms for your data and use case. Never redistribute the cache. For a deployed service, budget for professional licensed data with delisted instruments, historical corrections and corporate actions.

[2024 US market holiday calendar](https://ir.theice.com/press/news-details/2023/NYSE-Group-Announces-2024-2025-and-2026-Holiday-and-Early-Closings-Calendar/default.aspx)

`cargo run -- fetch MSFT` requests one symbol. If your access allows it, `cargo run -- collect 2024-01-02` requests the list for that date one symbol at a time. `cargo run -- collect year` requests all 33 codes. Failed requests leave existing cache files untouched. Run `cargo run -- coverage 2024-01-02` to count gaps in the local files. Always check the file’s fetchedAt field. Missing data does not prove delisting.

The exercise reads daily open, high, low, close and volume from the provider. It keeps today's historical copy separate from the synthetic practice path. It does not mix adjusted close with other fields. Vendor histories may be restated or split adjusted. We stop an individual replay on a reported in-year split and explicitly exclude cash distributions. This is a price-only illustration. The practice generator borrows the number 33386 from Part 2 as a seed. It creates a new series of daily candles.

## Information clocks

The example isolates the [Microsoft filing accepted on July 30, 2024](https://www.sec.gov/Archives/edgar/data/789019/000095017024087835/0000950170-24-087835-index.htm). We use SEC acceptance as a lower bound for this copy. An actual trading system would also need a receipt timestamp and processing latency. The hypothetical bot has no other news source. The filing and GDP examples are separate checks. They do not drive the moving-average rule.

The three estimates of annualized growth in US real GDP in the first quarter of 2024 are the [April release](https://www.bea.gov/news/2024/gross-domestic-product-first-quarter-2024-advance-estimate), [May release](https://www.bea.gov/sites/default/files/2024-05/gdp1q24-2nd.pdf) and [June release](https://www.bea.gov/news/2024/gross-domestic-product-third-estimate-corporate-profits-revised-estimate-and-gdp-industry). The exercise stops at the third release.

## The search experiment

We keep four fixed moving averages plus both ways to refit. The comparison uses daily changes in cents against zero-interest cash, after the stated costs, on the same 140 dates. Each strategy starts with the same capital. Compare the largest total with the largest centered total in each of 999 resamples. The correction adds one to both the exceedance count and number of draws. Ties count as exceedances.

The five-day circular block example is inspired by [White's Reality Check](https://onlinelibrary.wiley.com/doi/10.1111/1468-0262.00152). It assumes dependence within the block is informative about the process, and a sufficiently stable distribution. It resamples synchronized performance differences for a fixed family, without reconstructing prices or retraining in each resample. Results can change with block length. It cannot repair a missing candidate, hidden parameter search or bad data. Short, overlapping records and estimated p-values do not guarantee valid inference. Treat the outputs as a demonstration.
