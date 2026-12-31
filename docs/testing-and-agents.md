# Testing marrow and building agent loops

marrow is designed so a human or an AI agent can verify a screen deterministically
without a terminal, screenshots or pixel comparison.

## Headless test harness

`tui.TestApp<Msg>` is an in-memory terminal of a chosen size:

```blood
let app = tui.TestApp.new<Msg>(100u16, 30u16)
app.draw { mut v => app_view(mut state, mut v) }
```

`draw` performs the same layout, focus/hover settlement, rasterization and
encoding as the live runtime. It is safe to call repeatedly after state changes.

### Input simulation

| Need | API |
|---|---|
| Activate focused control | `app.press(terminal.KEY_ENTER, 0u8) -> Option<u32>` (message index) |
| Click a cell | `app.click(col, row) -> Option<u32>` |
| Feed raw bytes / escape sequences | `app.feed_bytes(bytes) -> Vec<terminal.Event>` |
| Resize | `app.resize(cols, rows)` |
| Advance time | `app.tick(dt_ns)` |
| Read a row / whole screen | `app.row(i)`, `app.text()` |
| Substring assertion | `app.contains("Save")` |
| ANSI output | `app.ansi_str()`, `app.ansi_len()` |

The returned `u32` indexes `app.rt.view.msgs`. Route it through the same
`update` used by the live app:

```blood
if app.press(terminal.KEY_ENTER, 0u8) is .Some(i) {
    update(mut state, app.rt.view.msgs[i])
}
app.draw { mut v => app_view(mut state, mut v) }
```

## Structured inspection for agents

`marrow.inspect_json(app)` returns pretty JSON for every retained node:

```json
{
  "index": 12,
  "parent": 11,
  "depth": 3,
  "kind": "button",
  "x": 4, "y": 8, "width": 10, "height": 1,
  "text": "Save",
  "clickable": true,
  "focusable": true
}
```

`marrow.inspect_tree(app)` renders an indented, human-readable tree with the
same bounds and `click`/`focus` flags. `marrow.snapshot(app)` returns the plain
screen text; `snapshot_ansi` the encoded stream.

### Recommended agent verify loop

1. Render the current state with `TestApp`.
2. Call `inspect_json` and parse the nodes.
3. Find the target by `text`/`kind`; read its `x,y,width,height`.
4. Prefer keyboard: focus with Tab and `press(KEY_ENTER)`. For pointer flows,
   `click(x + width/2, y)`.
5. Apply the returned message through the real `update`.
6. Re-render and assert on `inspect_json`/`contains`/`snapshot_diff`.

This exercises the actual component, layout and message wiring rather than a
mocked UI.

## State/unit testing

Reducers and state objects are plain Blood and need no `TestApp`:

- `marrow.ListState.handle_key`
- `marrow.table_key` / `tui.kit.TableState`
- `marrow.PaletteState.handle_key` + `filtered`
- `marrow.feed_input` / `tui.TextInputState`
- `marrow.snapshot_diff`

See `marrow/*_tests.blood` for 22 working examples.

## Golden snapshots and audits

```blood
assert marrow.snapshot_diff(want, marrow.snapshot(app)) is .None

let layout = tui.lint_layout(app.rt.view.decl, app.rt.laid)
let frame  = tui.audit_frame(app.rt.view.decl, app.rt.laid, app.rt.grid)
let focus  = tui.audit_focus(app.rt)
assert layout.len() == 0
```

Keep audits out of production render paths.

## Performance and allocation tests

Measure the allocation delta around one `app.draw` after warming. A static
component tree is allocation-free on warm frames; a dynamic tree has a small,
constant view-construction cost. `marrow/perf_tests.blood` pins both a zero
budget for static frames and a ceiling for rich frames:

```blood
let before = std.perf.heap_allocs()
app.draw { mut v => my_view(mut v) }
let delta = std.perf.heap_allocs() - before
assert delta <= 64   // or == 0 for a fully static view
```

Benchmarks live in `marrow/benchmarks.blood`:

```sh
blood bench -k bench_ --samples 8
```

## CI

```sh
blood test
blood check
blood lint
blood build counter.main
blood build showcase.main
```

`blood test` exits `2` if `-k` matches nothing; treat that as a typo. Blood is
pre-alpha and the workspace pins `0.0.25`; do not silently upgrade the pin in
CI without running `blood rewrite` and the full gate.
