---
name: marrow-testing
description: Test and inspect marrow/Blood TUI components headlessly with tui.TestApp, semantic JSON/tree snapshots, key/click simulation, golden diffs, layout audits and allocation/perf budgets. Use when adding or debugging a marrow widget, writing Blood TUI tests, verifying a screen without a TTY, or giving an agent structured UI state.
---

# Testing marrow UIs (headless, no TTY)

Every marrow component is testable without a terminal. The first-party
`tui.TestApp` renders, lays out, rasterizes and encodes frames in memory.

## Minimal test

```blood
test "my widget shows its label" {
    let app = tui.TestApp.new<Msg>(80u16, 24u16)
    app.draw { mut v => my_view(mut v) }
    assert app.contains("Save")
}
```

`app.draw` runs the same settle/render passes as the live runtime. Keep views
repeatable: the closure can run more than once.

## Simulating input

```blood
// Activate the focused button / control (returns the message index).
if app.press(terminal.KEY_ENTER, 0u8) is .Some(i) {
    update(mut state, app.rt.view.msgs[i])
}

// Mouse click at column/row (0-based cells).
if app.click(12u16, 4u16) is .Some(i) {
    update(mut state, app.rt.view.msgs[i])
}

// Feed raw bytes (split escape sequences safely) and get decoded events.
let events = app.feed_bytes([0x1Bu8, 0x5Bu8, 0x41u8]) // Up arrow
```

Key constants: `terminal.KEY_ENTER/ESCAPE/TAB/UP/DOWN/LEFT/RIGHT/HOME/END/
PAGE_UP/PAGE_DOWN/BACKSPACE/DELETE`, modifiers `terminal.MOD_SHIFT/CTRL/ALT`.
For printable keys use the Unicode code point, e.g. `113u32` for `q`.

After a state change, draw again before asserting:

```blood
app.draw { mut v => view(state, mut v) }
assert app.contains("Count: 1")
```

## Driving stateful widgets directly

Prefer testing the reducer/state object without rendering for logic:

```blood
let st = marrow.ListState.new()
assert marrow.ListState.handle_key(mut st, down_event, 10u64, 8u64)
assert st.selected == 1u64

let input = tui.TextInputState.single_line()
assert marrow.feed_input(mut input, key_event(104u32, 0u8)) == tui.InputAction.Changed
assert input.text() == "h"

let pal = marrow.PaletteState.new()
marrow.PaletteState.open_palette(mut pal)
let out = marrow.PaletteState.handle_key(mut pal, enter_event, items)
```

## Agent inspection (structured, not screenshots)

After `app.draw`:

```blood
let json = marrow.inspect_json(app)   // pretty JSON: index,parent,depth,kind,x,y,w,h,text,clickable,focusable
let tree = marrow.inspect_tree(app)   // indented tree with bounds + flags
let text = marrow.snapshot(app)       // plain screen rows
let ansi = marrow.snapshot_ansi(app)  // encoded ANSI
```

`NodeInfo` fields are stable for agents: `kind` is one of `box row col text
rich spacer divider divider-v button badge progress scroll overlay canvas
input`. Use `clickable`/`focusable` and the `x/y/width/height` bounds to decide
clicks. Example agent loop:

1. `inspect_json` to find a button by `text` and its bounds.
2. `app.click(x + width/2, y)` (or `app.press` after focusing).
3. Apply `app.rt.view.msgs[i]` through `update`.
4. `app.draw` again and re-inspect.

## Golden snapshots and layout audits

```blood
if let .Some(diff) = marrow.snapshot_diff(want, marrow.snapshot(app)) {
    // `diff` is a readable first-difference report
}

let issues = tui.lint_layout(app.rt.view.decl, app.rt.laid)
let frame_issues = tui.audit_frame(app.rt.view.decl, app.rt.laid, app.rt.grid)
let focus_issues = tui.audit_focus(app.rt)
assert issues.len() == 0
```

Do not leave `audit_*` on the normal render path; they are test-only.

## Performance / allocation tests

Measure the allocation delta around one `app.draw` after warming. A static
tree allocates zero times on warm frames; a dynamic tree has a small, constant
view-construction cost. `marrow/perf_tests.blood` enforces both:

```blood
test "warm frame allocation budget" {
    let app = tui.TestApp.new<Msg>(120u16, 40u16)
    for _ in 0..6u64 { app.draw { mut v => my_view(mut v) } }
    let before = std.perf.heap_allocs()
    app.draw { mut v => my_view(mut v) }
    let delta = std.perf.heap_allocs() - before
    assert delta == 0u64   // static view; use a tight ceiling for dynamic views
}
```

Do not assert zero for a view that interpolates strings or builds `Vec`s;
assert a tight per-frame budget instead.

Throughput lives in `marrow/benchmarks.blood`; run:

```sh
blood bench -k bench_ --samples 8
```

Keep benchmark views representative (real component trees, windowed data).
Report median ns/iter and the machine; never compare against ratatui without
running the matching Rust harness in `bench/ratatui-compare/` on the same box.

## Test file conventions

- Put tests in `*_tests.blood` next to the module, same `namespace marrow` for
  library internals; example apps may keep inline `test "..." {}` blocks.
- Each test file should define its own `Msg` enum name to avoid collisions when
  the workspace gathers tests.
- Use `blood test -k substring` while iterating; run the full
  `blood test && blood check && blood lint` before finishing.
- `blood test` exits `2` when zero tests match `-k`; that is a filter typo, not
  a code failure.
