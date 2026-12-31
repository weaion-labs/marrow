# ratatui comparison harness

A small headless Rust benchmark that mirrors the three Blood scenarios in
`marrow/benchmarks.blood`:

- `dense_dashboard` - header, sparkline, gauge, 18-row table, footer
- `windowed_table_2000` - 2,000 rows of data rendered through ratatui's table
- `list_500_visible` - 500 list items with selection

## Run

```sh
cd bench/ratatui-compare
cargo run --release
```

It uses `ratatui`'s `TestBackend` at a fixed 120×40, so it needs no TTY and
measures widget construction + layout + buffer diff. Compare the printed
median with:

```sh
cd ../..
blood bench -k bench_ --samples 8
```

## Fairness notes

- The Blood number runs the real marrow component tree through Blood's retained
  layout/raster and **encodes ANSI** into an output buffer. This Rust harness
  uses `TestBackend`, which applies cell diffs to memory and does **not** encode
  ANSI. To include ANSI encoding, switch the backend to
  `CrosstermBackend::new(std::io::sink())` with a fixed viewport and re-run.
- ratatui's `List`/`Table` only lay out visible rows; the Blood
  `bench_select_list` scenario intentionally renders all 500 nodes to measure
  raw retained-node throughput. Compare the **table** scenarios for the
  virtualized/windowed-data story.
- Use the same machine, power profile and terminal size. Release profiles here
  enable thin LTO and keep overflow checks on, matching Blood's release
  overflow-check behavior.
- These are CPU render numbers, not end-to-end terminal latency.

Do not publish cross-language claims without running both sides and disclosing
these caveats.
