# Migrating from ratatui

This maps ratatui/crossterm concepts to Blood + marrow. The biggest
differences are the event loop (provided for you), state ownership (Blood
borrowing, no lifetimes), and retained vs immediate rendering.

## Concept map

| ratatui / crossterm | marrow / Blood |
|---|---|
| `Terminal<CrosstermBackend<Stdout>>` + `enable_raw_mode` + `EnterAlternateScreen` | `marrow.run` + `marrow.Config` (alt screen, mouse, kitty, title, cleanup) |
| `loop { terminal.draw(...)?; event::read()? }` | `marrow.run(state, config, view, update, on_key)` |
| `Frame`, `f.render_widget(widget, area)` | `mut v: tui.View<Msg>` builders inside `view` |
| `Layout::vertical/horizontal` + `Constraint::{Length,Min,Percentage,Fill}` | `v.col/v.row` with `tui.Box { width/height: .fixed(n)/.Fill/.Percent(p)/.FillWeight(w), gap, padding }`; helpers `screen/grow/sidebar` |
| `Block::default().borders().title()` | `marrow.card/panel/modal` or `tui.Box { border, border_color, padding }` |
| `Paragraph`, `Span`, `Line`, `Style` | `v.text`, `v.rich { v => v.span(...) }`, `tui.Style` / named options |
| `List` + `ListState` | `marrow.select_list` + `marrow.ListState` (or `tui.VList` for huge variable rows) |
| `Table` + `Row` + `Cell` + `TableState` | `marrow.data_table` + `tui.kit.TableState` |
| `Tabs` | `marrow.tabs_bar` |
| `Gauge` / `LineGauge` | `marrow.progress` / `progress_percent` |
| `Sparkline` | `marrow.sparkline` |
| Custom chart / canvas | `marrow.area_chart`/`bar_row`, or raw `v.canvas` + `tui.paint_canvas` |
| `Clear` + `Block` popup | `marrow.modal` / `confirm` / `v.overlay` |
| `Toast` ecosystem crates | `marrow.ToastState` + `toast_stack` |
| `TextArea` / `tui-textarea` | `tui.TextInputState` + `marrow.text_field/labeled_field/search_bar` |
| Key matching `KeyCode::Char('q')` | `marrow.is_quit_key(ev)`, `marrow.nav(ev)`, `tui.matches_chord(tui.chord(...), ev)` |
| Mouse events `MouseEvent` | `terminal.Event.Mouse { kind, button, col, row, .. }`, `marrow.is_left_click` |
| Background tasks + channels | `std.tasks` + `std.sync.Channel` + `terminal.WakeChannel` (advanced custom loop); `marrow.run` owns the UI inbox |
| `TestBackend` buffer assertions | `tui.TestApp` + `contains`/`row`/`inspect_json`/`snapshot` |

## Counter, side by side

### ratatui (shape only)

```rust
let mut count = 0u64;
loop {
    terminal.draw(|f| {
        let area = f.area();
        let block = Block::default().title("counter").borders(Borders::ALL);
        f.render_widget(Paragraph::new(format!("Count {count}")).block(block), area);
    })?;
    if let Event::Key(k) = event::read()? {
        if k.code == KeyCode::Char('q') { break; }
        if k.code == KeyCode::Up { count += 1; }
    }
}
```

### marrow

```blood
fn view(s: State, mut v: tui.View<Msg>) {
    marrow.screen(mut v) { mut v =>
        marrow.card(mut v, "c") { mut v =>
            v.text("Count ${s.count}")
            marrow.button_primary(mut v, "add", "+1", .Add)
        }
    }
}
fn update(mut s: State, m: Msg) -> tui.Action {
    match m { .Add => { s.count += 1; .Redraw } }
}
fn on_key(mut s: State, ev: terminal.Event, _b: [u8]) -> tui.Action {
    if marrow.is_quit_key(ev) { return .Quit }
    match marrow.nav(ev) { .Up => { s.count += 1; .Redraw } _ => .None }
}
```

The terminal lifecycle, alternate screen, resize, mouse, focus and cleanup are
handled by `marrow.run`.

## State and events

- In ratatui you often keep widget state structs and call their `handle_event`
  from one event loop. In marrow the same idea exists, but reducers return
  whether the UI changed and the runtime schedules the frame:
  `ListState.handle_key`, `table_key`, `PaletteState.handle_key`,
  `feed_input`.
- Widget messages (button presses, list row clicks, palette submits) are routed
  through your `update` automatically; raw events that no widget consumes reach
  `on_key`.
- For async work, spawn Blood tasks that send your `Msg` into a
  `std.sync.Channel` and wake the UI with a `terminal.WakeChannel`; the advanced
  path uses `tui.Runtime` directly (see the Blood `tui` README "Updates from a
  task"). The simple `marrow.run` inbox is sized for UI messages.

## Styling

ratatui `Style` uses builder methods; marrow uses typed value structs and flat
named options plus a semantic `tui.Theme`. Prefer theme tokens
(`th.accent`, `th.border`, `th.selected`, ...) over hard-coded colors so dark,
light and 16-color terminals all remain legible.

## Testing translation

- `TestBackend` + `assert_buffer_eq!` -> `TestApp` + `snapshot_diff`.
- Searching the buffer -> `app.contains("text")` or `inspect_json` node queries.
- Simulating keys -> `app.press(KEY_ENTER, mods)`; clicks -> `app.click(x, y)`.

## What you give up (for now)

Blood is pre-alpha and marrow is a young library: fewer exotic widgets than the
ratatui crate ecosystem, a pinned compiler version, and faster-moving upstream
APIs. In exchange you get a coherent themed kit, Blood's fast incremental
compiler, no lifetime annotations, built-in agent inspection, and a retained
renderer with damage-tracked output.
