# AGENTS.md - marrow

You are working in **marrow**, an ergonomic, batteries-included Terminal UI
toolkit written in **Blood** and built on Blood's first-party retained
[`tui`](https://github.com/anomalyco/blood/tree/dev/pkg/tui) + `terminal`
packages. The goal is the fastest, easiest, most agent-friendly way to build
a terminal app in Blood.

## Toolchain (do not guess)

- This workspace is pinned to **Blood `0.0.25`** in `workspace.blood`. Blood is
  pre-alpha and breaks syntax/APIs between releases, so the online docs (which
  track newer versions) can be wrong for this checkout.
- The exact local API contract is the vendored Blood skill:
  - `.opencode/skills/blood/SKILL.md`
  - `.opencode/skills/blood/pkg.sig` (every `tui.*`, `terminal.*`, `std.*` signature for 0.0.25)
  - `.opencode/skills/blood/references/`
- Prefer the compiler over memory:
  - `blood show tui.View.button` / `blood show --docs tui.run`
  - `blood map --sig 'tui.*'`
  - `grep -n "fn tui.View.xxx" .opencode/skills/blood/pkg.sig`

## Repository layout

```
workspace.blood            # members: marrow + examples/*, toolchain pin
package.lock               # locked Blood packages + provenance
marrow/                    # the library (namespace `marrow`, many files)
  core.blood               # Config + run() shell
  theme.blood tone.blood   # semantic theme + tones
  keys.blood               # event/nav/key predicates
  layout.blood             # screen/center/sidebar/stacks/scroll
  controls.blood           # buttons, checkbox, toggle, radio, segmented, tabs
  fields.blood             # event->KeyEvent bridge, text fields/search
  lists.blood              # ListState + select_list
  data.blood               # data_table over tui.kit.TableState
  charts.blood             # sparkline, area chart, bar row
  feedback.blood           # toasts, modal, confirm
  palette.blood            # fuzzy command palette + reducer
  inspect.blood            # JSON/tree/snapshot inspector for agents
  *_tests.blood            # headless component/unit tests
  perf_tests.blood         # warm-frame allocation guards
  benchmarks.blood         # blood bench scenarios
examples/
  counter/                 # minimal app (Copy state)
  showcase/                # every widget, forms, palette, overlays, table
bench/ratatui-compare/     # Rust ratatui frame-time comparison harness
.github/workflows/ci.yml   # Blood 0.0.25 test/check/lint/build CI
.opencode/skills/
  blood/                   # vendored exact Blood skill + signatures
  marrow/                  # how to build marrow apps
  marrow-testing/          # headless testing + agent inspection
docs/                      # getting started, components, testing, perf, migration
CONTRIBUTING.md CHANGELOG.md README.md LICENSE
```

## Commands (run from the repo root)

```sh
blood test                 # inner loop: compiles + runs reached tests
blood check                # type/ownership/capability check (all members)
blood lint                 # style + soundness lints (must be 0 findings)
blood build counter.main   # build an example binary
blood build showcase.main
blood bench -k bench_      # throughput benchmarks
```

The finish gate for any change is `blood check`, `blood lint`, `blood test`,
and, when touching examples or the runner, `blood build counter.main
showcase.main`.

## Blood rules that bite here

- No `let mut`: locals are mutable until borrowed. Write `let x = ...`.
- No trailing `;` and no `/* */` comments (`//` and `///` only).
- Call-site modes matter: pass `mut x` for exclusive params and `move x` for
  ownership. Dot calls (`x.foo()`) insert `mut` automatically.
- `v[i]` traps on out of range; use `v.get_view(i)` / `v.get_cloned(i)` when
  the index is untrusted.
- String interpolation is `"hi ${name}"` / `"$name"`; there is no `+` on `str`.
- `Vec.with_capacity<T>(n)` uses a single colon before the type argument; do not write Rust's `::<T>`.
- Immediate trailing-block closures can capture the environment. **Stored**
  `fn(..)` values cannot capture; do not store user callbacks in structs.
- Match must be exhaustive; use `_ =>`.
- `pop()`/`get()`/`find()` fail with `NotFound`; handle with `?`, `?? default`,
  `try { .. } catch { std.NotFound { .. } => .. }`, or use `try_pop()`.
- A program root (`main`/`test`) is the only place that may `provide { std.sys.Host, ... }`.
  Library helpers declare `needs { ... }` instead.

## Building components (house patterns)

- Everything is a free function in `namespace marrow` taking
  `mut v: tui.View<Msg>` first; do not add methods onto `tui` types.
- Prefer the open/close pattern for containers that wrap user content:
  `let g = v.open_col_keyed(key, box); defer v.end(move g); body(mut v)`.
  This is the exact rule from `tui/INTERFACE.md` and avoids leaked scopes.
- Use **flat named options** (`v.text(s, bold: true, foreground: c)`) and
  semantic theme tokens from `v.theme()` (`th.accent`, `th.border`,
  `th.selected`, surfaces, pens). Do not hard-code RGB except in chart/contrast
  helpers.
- Stateful or dynamically reordered widgets need a stable `key`; repeated
  children use `v.indexed(i)` / `v.keyed(k)` so focus/hover stay pinned.
- Keep `draw` repeatable: it may run several times per frame while focus/hover
  settle. Never mutate external state or do I/O in a view.
- Big lists/tables must window/virtualize (`marrow.data_table` already windows;
  use `tui.VList` for variable-height rows). Do not render 10k rows.

## Testing and agent inspection

Every component gets a headless test using `tui.TestApp` (no TTY, no flakiness):

```blood
let app = tui.TestApp.new<Msg>(80u16, 24u16)
app.draw { mut v => my_view(mut v) }
assert app.contains("some text")
if app.press(terminal.KEY_ENTER, 0) is .Some(i) {
    update(mut state, app.rt.view.msgs[i])
}
```

For agent-verifiable structure use `marrow.inspect_json(app)`,
`marrow.inspect_tree(app)`, and `marrow.snapshot(app)`. See
`.opencode/skills/marrow-testing/SKILL.md`.

## Performance contract

- The retained renderer and static views allocate zero times on warm frames;
  dynamic views have a small constant construction cost. Reuse state structs,
  `Vec` capacities and `TextInputState`, and never build strings/vectors per
  cell when a borrowed span works. `marrow/perf_tests.blood` enforces a zero
  budget for static views and a ceiling for rich views.
- Measure throughput with `blood bench` and allocations with
  `std.perf.heap_allocs()`; do not claim speedups without a reproducible
  benchmark.
- The renderer is the first-party retained/damage-tracked `tui` engine. marrow
  adds the component/framework layer; credit upstream and do not claim to have
  written the terminal renderer.

## Commits

This folder is a git repository. Keep commits focused, ensure the gate is
green before committing, and write messages in the imperative mood.
