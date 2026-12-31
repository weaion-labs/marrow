# Performance

marrow is a component layer over Blood's first-party retained `tui` engine.
The performance story has two parts: the renderer's architecture and how you
write views.

## Why it is fast

- **Retained node tree (Structure-of-Arrays).** Layout declarations and laid-out
  rectangles live in flat `Vec`s (`Decl`, `Laid`), not a tree of boxed widgets.
- **Whole-cell integer layout.** No floating point in layout; measure/flex/place
  are tight integer passes with explicit min/max and fill weights.
- **Damage-tracked raster.** The terminal `Grid` keeps front/next cell buffers
  and per-row damage; unchanged cells are not re-emitted.
- **Warm-frame reuse.** Slab collections, `PaintScratch`, the grapheme pool and
  the output `Bytes` encoder reuse capacity across frames. The intended steady
  state is zero heap allocation per frame.
- **Windowed data.** `data_table` renders only the visible window around
  `TableState.offset`; `tui.VList` provides a Fenwick-tree variable-height
  virtual list for logs and feeds.
- **Single buffered write.** The runtime coalesces output and uses synchronized
  output where the terminal supports it.

## Measured numbers

Host: this development machine, Blood `0.0.25`, `blood bench` release (`-O3`),
8 samples, headless `TestApp` (layout + raster + ANSI encode, no TTY write).

| Benchmark | Median ns/iter | p95 | Peak RSS |
|---|---:|---:|---:|
| `bench_dense_dashboard` | ~33,182 ns (33 µs) | ~39,219 ns | 2.7 MiB |
| `bench_windowed_table` (2,000 rows, 36 visible) | ~53,426 ns (53 µs) | ~53,560 ns | 3.1 MiB |
| `bench_select_list` (500 rows, all rendered) | ~217,584 ns (218 µs) | ~218,728 ns | 3.1 MiB |

These are marrow component-tree numbers. Re-run on your hardware:

```sh
blood bench -k bench_ --samples 8
blood bench -k bench_windowed_table --save marrow-table
# after a change:
blood bench -k bench_windowed_table --compare marrow-table
```

Treat the exact figures as machine-specific; the ratios and allocation counts
are the durable signal.

## Keeping your app fast

1. **Keep `view` allocation-light.** Do not build large strings or `Vec`s per
   row unless the data changed. Prefer borrowed `str` and prebuilt state.
2. **Window long content.** Use `data_table`, or `tui.VList` in a
   `scroll_area`. Do not `select_list` 10,000 entries.
3. **Stable keys.** Key dynamic/interactive containers so focus/hover and the
   retained identity stay stable across reorders.
4. **Reuse state.** Keep `TextInputState`, `ListState`, `TableState`, filters
   and cached rows in your app state instead of recreating them each frame.
5. **Avoid hidden clones.** Indexing a `Vec<Vec<str>>` borrows; `.clone()` only
   when ownership must escape. Use `get_view`/`get_cloned` for untrusted indices.
6. **Measure allocations.** Add a warm-frame `heap_allocs()` assertion for hot
   screens and `blood profile <entry> --alloc` when investigating.
7. **Batch updates.** The runtime already coalesces messages and renders once
   per settle; avoid forcing multiple redraws from one input.

## Comparing with ratatui fairly

Ratatui is immediate-mode: each frame you rebuild widgets into a buffer, and
its backend diffs buffers before writing. marrow retains the node tree and
damage state across frames. Both are fast; the trade-offs differ. To compare on
the same machine and workload, use the provided Rust harness:

```sh
cd bench/ratatui-compare
cargo run --release
```

It prints median frame time for a dense dashboard, a windowed 2,000-row table
and a 500-item list using ratatui's `TestBackend` at a fixed 120×40 (widget
build + layout + buffer diff, no real TTY I/O or ANSI encoding). A
`CrosstermBackend<std::io::Sink>` variant can add ANSI encoding; see the harness
README. Match the Blood scenarios in `marrow/benchmarks.blood` as closely as
possible: same row counts, same visible height, same content density, release
optimizations and overflow checks.

### Same-machine preliminary comparison (Blood 0.0.25 vs ratatui 0.29)

Both harnesses were run on the same machine, 120×40, release optimizations,
median of 300 iterations after warmup. The Blood number goes through the real
marrow component tree and **encodes ANSI**; the ratatui number uses
`TestBackend` (buffer diff only, no ANSI encode). Widget trees are similar in
density but not byte-identical, so treat this as directional, not a formal
benchmark.

| Scenario | marrow | ratatui |
|---|---:|---:|
| Dense dashboard (stats, sparkline, gauge/area, 18-row table, footer) | **~33 µs** | ~119 µs |
| Windowed 2,000-row table (36 visible, 5 columns) | **~53 µs** | ~136 µs |
| 500-item list | ~218 µs (builds all 500 nodes) | **~162 µs** (lays out visible only) |

The dense and windowed-table results favor the retained SoA + damage-tracked
design even though the Blood path additionally encodes ANSI. The list result is
the honest counterpoint: `marrow.select_list` intentionally builds every row,
while ratatui's `List` virtualizes to the viewport. For large lists use
`tui.VList` inside `marrow.scroll_area` (the virtualized path) rather than
`select_list`. Re-run both harnesses on your hardware before quoting numbers.

Caveats for an honest comparison:

- The Blood number includes marrow components **and** ANSI encoding into the
  retained output buffer; the Rust sink path includes ratatui buffer diffing and
  ANSI encoding into a discarded writer.
- `select_list` renders all 500 nodes (no virtualization) while ratatui's `List`
  only lays out visible items; that scenario intentionally measures raw node
  throughput, not equivalent virtualized lists. Compare the table scenario for
  the virtualized-data story.
- Terminal I/O latency, not CPU render, dominates many real apps; benchmark
  with a real PTY (`examples/` + the PTY harness in the repo history) for
  end-to-end feel.
- Blood is pre-alpha and its optimizer/codegen differs from rustc; re-measure
  per Blood version.

Do not publish cross-language speed claims without running both harnesses on
the same machine and disclosing these caveats.
