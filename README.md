# marrow

> The ergonomic, agent-friendly TUI toolkit for [Blood](https://blood-lang.org).
> Build beautiful, fast terminal apps with one `run` call, 40+ components,
> semantic theming, a fuzzy command palette, and headless JSON inspection for
> AI agents.

[![Blood](https://img.shields.io/badge/Blood-0.0.25-crimson)]()
[![CI](https://github.com/weaion-labs/marrow/actions/workflows/ci.yml/badge.svg)](https://github.com/weaion-labs/marrow/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-MIT-blue)]()

Blood is a memory-safe, garbage-collector-free systems language from Anomaly
(the makers of OpenCode), with compile-time ownership, typed effects and
incremental checking. `marrow` makes its retained-mode terminal UI engine
pleasant to build real apps with.

```blood
marrow.run(mut state, marrow.Config { title: "my app" }, view, update, on_key)
```

No manual raw-mode/alt-screen setup, no wake-channel boilerplate, no event-loop
plumbing, no lifetimes. Describe your screen from state; marrow and the
first-party `tui` renderer do the rest. Ships with a signature **oxblood &
crimson** default theme (`ThemePreset.Marrow`, with `Dark` and `Light` presets
available).

<p align="center">
  <img src="docs/assets/overview.png" alt="marrow showcase overview in the default oxblood crimson theme" width="900">
</p>

<details open>
<summary><b>More screenshots</b> (command palette, data table, controls)</summary>

| Command Palette & Toast | Data Table & Load Bars |
| :---: | :---: |
| ![Command palette overlay](docs/assets/palette.png) | ![Data table and load bars](docs/assets/data.png) |

| Interactive Controls & List |
| :---: |
| ![Interactive controls and selectable list](docs/assets/controls.png) |

</details>

---

## Why marrow

Building a terminal app in most ecosystems means choosing between a low-level
renderer (you wire the terminal, event loop, focus, diffing and widgets
yourself) or a component library that hides the renderer behind a heavy
immediate-mode API. marrow gives you both layers done:

- **One-call app shell.** `marrow.run` creates the retained `Runtime`, detects
  terminal capabilities, owns the wake channel + message inbox, and runs the
  event loop with clean teardown.
- **A real component library.** Buttons, checkboxes, switches, radios,
  segmented controls, tabs, text fields, search bars, selectable lists,
  windowed tables, charts, stats, alerts, toasts, modals, confirm dialogs and a
  fuzzy command palette, all themed and focus/hover/mouse aware.
- **Fast by architecture.** Whole-cell integer flex layout, Structure-of-Arrays
  nodes, retained front/back buffers with row damage, glyph pooling,
  allocation-free warm frames, and windowed/virtualized data. You do not pay to
  re-render cells that did not change.
- **Agent-native.** Every screen renders headlessly; `inspect_json` emits a
  stable semantic tree (kind, bounds, text, focus/clickability) so coding agents
  can see and test the UI without a terminal or screenshots. Ships Blood and
  marrow skills for OpenCode-compatible agents.
- **Testable by default.** `tui.TestApp` renders in memory; simulate keys,
  clicks, paste and resize; assert text, messages, layout audits and snapshots.

### vs Ratatui (and similar immediate-mode libraries)

Ratatui is excellent and proven; marrow makes different trade-offs tuned for
Blood and for AI-assisted development:

| Concern | Ratatui (Rust) | marrow (Blood) |
|---|---|---|
| Rendering model | Immediate-mode; rebuild widgets + diff buffer each frame | Retained node tree + damage-tracked cell diff; warm frames reuse slabs/scratch |
| Event loop / terminal setup | You wire crossterm, raw mode, alternate screen, poll loop | `marrow.run` handles host, probes, wake channel, resize, cleanup |
| Stateful widgets | You own state and wire events per widget | State structs + reducers (`ListState`, `TableState`, `PaletteState`, `TextInputState`) with key handlers |
| Components | Core primitives; richer widgets via extra crates | One coherent, themed set incl. palette, toasts, charts, forms |
| Ownership/lifetimes | Lifetime-heavy buffer/widget borrowing | Blood ownership with no lifetime annotations |
| Agent inspection | Snapshot strings / custom | Stable JSON semantic tree + text/ANSI snapshots built in |
| Tests | `TestBackend` buffer assertions | `TestApp` + message routing + JSON tree + layout/focus audits |
| Data scale | You implement scrolling/state | Windowed `data_table`, `ListState`, `tui.VList` for variable rows |

We do **not** claim a measured win over Ratatui without running it. A
reproducible head-to-head harness lives in
[`bench/ratatui-compare/`](bench/ratatui-compare). Run both on the same machine
and compare median ns/frame for the same widget tree.

---

## Measured performance (this machine, Blood `-O3`)

From `blood bench -k bench_` (headless retained pipeline, median of 8 samples):

| Scenario | Median ns/iter | p95 |
|---|---:|---:|
| Dense dashboard (header, stats, charts, 18-row table, hints) | **~33 µs** | ~39 µs |
| Windowed table (2,000 rows of data, 36 visible) | **~53 µs** | ~54 µs |
| 500-row select list (full node throughput) | **~218 µs** | ~219 µs |

That is tens of thousands of dense frames per second of layout+render+encode
headroom before terminal I/O. Reproduce:

```sh
blood bench -k bench_ --samples 8
```

A same-machine head-to-head with ratatui 0.29 (`bench/ratatui-compare`) shows
the retained/damage-tracked design leading on a dense dashboard (~33 µs vs
~119 µs) and a windowed 2,000-row table (~53 µs vs ~136 µs), while ratatui's
virtualized list is faster on a naive all-rows list. These are directional
microbenchmarks with non-identical widget trees; see
[performance](docs/performance.md#same-machine-preliminary-comparison-blood-0025-vs-ratatui-029)
for the caveats and reproduce both.

The retained renderer allocates **zero times on warm static frames**, enforced
by `marrow/perf_tests.blood`; dynamic views spend a small, bounded number of
allocations while building their own strings and vectors. Reused slabs,
scratch buffers, the glyph pool and the `Bytes` encoder keep the renderer path
allocation-free. Measure with `blood bench` and `std.perf.heap_allocs()` as
shown in the testing guide.

---

## Quick start

This repository is a Blood **workspace** pinning Blood `0.0.25`.

```sh
# 1. Install Blood 0.0.25 if needed: https://github.com/anomalyco/blood/releases
blood --version

# 2. Clone the workspace and enter its root (the folder containing workspace.blood)
git clone https://github.com/weaion-labs/marrow.git
cd marrow

# 3. Try the examples (deps are fetched and locked on first build)
blood test
blood run counter.main
blood run showcase.main
```

### Use marrow in your own Blood app

Inside this workspace, add a member under `examples/` (or any folder matched by
`members`). For a standalone project, depend on the git repository:

```sh
blood pkg add github:weaion-labs/marrow --path marrow --branch main --caps Env --allow-ffi
blood pkg lock
```

or write the manifest entry:

```blood
Dep {
    name: "marrow",
    source: .Git { url: "https://github.com/weaion-labs/marrow.git", branch: "main", path: "marrow" },
    caps: [.Env],
    allow_ffi: true,
}
```

For a pinned release, once `v0.1.0` is tagged replace `--branch main` with
`@v0.1.0` (or `branch: "main"` with `tag: "v0.1.0"`). A standalone app also
needs the transitive `Grant` for the `terminal` FFI leaf printed by
`blood pkg add ... --dry-run`; see
[Getting started](docs/getting-started.md#4-use-marrow-from-a-standalone-project).
If the repository is private, the git fetch needs credentials with access to
`weaion-labs/marrow`.

The app's `main` grants the host services (only a program root may):

```blood
provide { std.sys.Host, std.os.Libc, std.os.ExitCleanup,
          terminal.HostSys, terminal.TermWakeCtlSys } {
    let state = State { n: 0 }
    marrow.run(
        mut state,
        marrow.Config { title: "my app" },
        { mut s, mut v => view(s, mut v) },
        { mut s, move m => update(mut s, m) },
        { mut s, ev, b => on_key(mut s, ev, b) },
    )
}
```

---

## Minimal counter shape

```blood
namespace counter

@derive(Copy) enum Msg { Add }
@derive(Copy) struct State { n: u64 }

fn view(s: State, mut v: tui.View<Msg>) {
    marrow.screen(mut v) { mut v =>
        v.text("Count ${s.n}", bold: true)
        marrow.button_primary(mut v, "add", "+1", .Add)
    }
}
fn update(mut s: State, m: Msg) -> tui.Action {
    match m { .Add => { s.n += 1; .Redraw } }
}
fn key(_s: State, ev: terminal.Event, _b: [u8]) -> tui.Action {
    if marrow.is_quit_key(ev) { .Quit } else { .None }
}
pub fn main() -> u8 {
    // Wrap marrow.run in the provide { ... } block shown above.
    0
}
```

The complete runnable version with keys, layout and hints is
[`examples/counter/main.blood`](examples/counter/main.blood). The full kitchen
sink is [`examples/showcase/main.blood`](examples/showcase/main.blood).

---

## Component catalog

| Category | Components |
|---|---|
| Layout | `screen`, `center`, `grow`, `vstack`, `hstack`, `padded`, `padded_xy`, `sidebar`, `scroll_area`, `spring` |
| Chrome | `header`, `header_sub`, `divider`, `status_bar`, `key_hints`, `badge`, `pill`, `alert`, `stat` |
| Overlays | `card`, `panel`, `modal`, `confirm`, `toast_stack` + `ToastState` |
| Controls | `button_primary`, `button_danger`, `button_ghost`, `checkbox`, `toggle`, `radio`, `segmented`, `tabs_bar` |
| Input | `text_field`, `labeled_field`, `search_bar`, `feed_input`, `event_key` |
| Data | `ListState` + `select_list`, `data_table` + `table_state`/`table_key` |
| Visualization | `sparkline`, `area_chart`, `bar_row`, `progress`, `progress_percent`, `spinner` |
| Navigation | `command_palette` + `PaletteState`/`PaletteOutcome`, fuzzy filtering |
| Theming | `theme_dark/light`, `with_accent`, `contrast_on`, `Tone` |
| Agent/test | `inspect_json`, `inspect_tree`, `inspect_nodes`, `snapshot`, `snapshot_ansi`, `snapshot_diff` |

Every widget is a free function in `namespace marrow` over `tui.View<Msg>`, so
you can mix marrow components with raw `tui` builders and your own widgets.

---

## For coding agents

This repo is designed to be operated by agents:

- `.opencode/skills/blood/` - the exact Blood 0.0.25 skill and full signature DB.
- `.opencode/skills/marrow/` - marrow app/component patterns and pitfalls.
- `.opencode/skills/marrow-testing/` - headless tests, JSON inspection, audits, benchmarks.
- `AGENTS.md` - repo-specific commands and hard rules.

An agent can build and verify a screen with no TTY:

```blood
let app = tui.TestApp.new<Msg>(100u16, 30u16)
app.draw { mut v => my_view(mut v) }
let tree = marrow.inspect_json(app)   // parseable semantic tree
assert app.contains("Save")
```

---

## Documentation

- [Getting started](docs/getting-started.md)
- [Component guide](docs/components.md)
- [Testing and agent inspection](docs/testing-and-agents.md)
- [Performance and ratatui comparison](docs/performance.md)
- [Migrating from ratatui](docs/ratatui-migration.md)

## Status and compatibility

Blood and its `tui` package are **early pre-alpha with no backward
compatibility before 1.0**. marrow therefore pins and tests against Blood
**0.0.25**. When Blood updates, expect to run `blood rewrite` and adjust a few
signatures; the vendored `pkg.sig` and `blood show` make this mechanical.

## License

MIT. marrow depends on Blood's first-party `tui`, `terminal`, `ui.tokens`,
`ui.doc` and `fuzzy` packages (MIT, Copyright Anomaly).
