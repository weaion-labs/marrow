# marrow component guide

All components are free functions in `namespace marrow`. They take
`mut v: tui.View<Msg>` first and are composed inside layout containers.
Options are flat named arguments; omit any to use the themed default.

For the authoritative signature of anything:

```sh
blood show marrow.data_table
grep -n "pub fn data_table" marrow/data.blood
```

---

## Layout

```blood
marrow.screen(mut v) { v => ... }                 // Fill/Fill base-background column
marrow.center(mut v) { v => ... }                 // center child on both axes
marrow.grow(mut v) { v => ... }                   // Fill/Fill column region
marrow.vstack(mut v, gap: 1) { v => ... }
marrow.hstack(mut v, gap: 1) { v => ... }
marrow.padded(mut v, 1) { v => ... }
marrow.padded_xy(mut v, 2, 1) { v => ... }
marrow.sidebar(mut v, 24, { v => nav }, { v => main })
marrow.scroll_area(mut v, "scroll-id") { v => ... }
marrow.spring(mut v)                              // flexible spacer
```

Layout uses whole-cell integer flex (`Hug`, `Fixed(n)`, `Fill`,
`FillWeight(w)`, `Percent(p)`), with `Align`/`Justify`, padding, borders and
gap. Prefer semantic helpers; drop to raw `v.col`/`v.row`/`v.box` when needed.

## Text and chrome

```blood
marrow.header(mut v, "Title")
marrow.header_sub(mut v, "Title", "subtitle")
marrow.divider(mut v)
marrow.status_bar(mut v, "status-id", "left", "right")
marrow.key_hints(mut v, "hints-id", hints)       // Vec<marrow.Hint{key,label}>
marrow.badge(mut v, "NEW", marrow.Tone.Accent)   // colored text
marrow.pill(mut v, "healthy", marrow.Tone.Ok)    // tinted background pill
marrow.alert(mut v, "alert-id", marrow.Tone.Warn, "Title", "message")
marrow.stat(mut v, "stat-id", "CPU", "42%", marrow.Tone.Ok)
```

`Tone` is `Neutral | Accent | Info | Ok | Warn | Danger`.

## Cards and overlays

```blood
marrow.card(mut v, "card-id") { v => ... }
marrow.panel(mut v, "panel-id", "Title") { v => ... }
marrow.modal(mut v, "modal-id", "Title") { v => ... }
marrow.confirm(mut v, "confirm-id", "Delete?", "This removes the item.",
    Msg.ConfirmYes, Msg.ConfirmNo)
```

Toasts are stateful:

```blood
let toasts = marrow.ToastState.new()
marrow.ToastState.push(mut toasts, marrow.Tone.Ok, "Saved")
marrow.toast_stack(mut v, "toasts", toasts.items)
marrow.ToastState.dismiss_last(mut toasts)
```

## Buttons and selection controls

```blood
marrow.button_primary(mut v, "ok", "Save", Msg.Save)
marrow.button_danger (mut v, "del", "Delete", Msg.Delete)
marrow.button_ghost  (mut v, "cancel", "Cancel", Msg.Cancel)

marrow.checkbox(mut v, "notify", "Notifications", s.notify, Msg.ToggleNotify)
marrow.toggle  (mut v, "dark", "Dark mode", s.dark, Msg.ToggleDark)
marrow.radio   (mut v, "m0", "Compact", s.mode == 0, Msg.SetMode { i: 0 })

marrow.segmented(mut v, "seg", ["One","Two","Three"], s.tab,
    { i => Msg.SetTab { i: i } })
marrow.tabs_bar(mut v, "tabs", ["Overview","Data"], s.tab,
    { i => Msg.SetTab { i: i } })
```

Controls are real retained buttons: Tab moves focus, Enter/Space activates,
and clicks work out of the box.

## Text input

```blood
let input = tui.TextInputState.single_line().with_text("")
// or .multiline(), .with_history_limit(...)

marrow.text_field(mut v, "field", mut s.input, "placeholder")
marrow.labeled_field(mut v, "field", "Name", mut s.input, "placeholder")
marrow.search_bar(mut v, "search", mut s.query, "Search...")
```

Forward keys from your handler:

```blood
let action = marrow.feed_input(mut s.input, ev)
// action is tui.InputAction: None | Changed | Submit | Cancel
```

`event_key(ev)` converts a `terminal.Event.Key` to `tui.KeyEvent` if you need
`TextInputState.handle_key` directly.

## Lists

`ListState` is a small `Copy` cursor:

```blood
let list = marrow.ListState.new()
marrow.ListState.select(mut list, 3, items.len())
marrow.ListState.next(mut list, items.len())
marrow.ListState.prev(mut list)
marrow.ListState.first(mut list)
marrow.ListState.last(mut list, items.len())
let moved = marrow.ListState.handle_key(mut list, ev, items.len(), 8)
```

Render:

```blood
marrow.select_list(mut v, "menu", items, s.list,
    { i => Msg.Pick { i: i } })
```

Rows are clickable and the highlighted row uses the selected surface.
`select_list` renders all items; for thousands of variable-height rows use
`tui.VList` inside `marrow.scroll_area`.

## Tables

`data_table` windows rows around a `tui.kit.TableState` and shares column
width equally:

```blood
let table = marrow.table_state()                 // tui.kit.TableState
marrow.data_table(mut v, "team", headers, rows, s.table, 10)
let changed = marrow.table_key(mut s.table, ev, rows.len(), 10)
```

`headers: [str]`, `rows: [Vec<str>]`. The state also supports sorting via
`tui.kit.TableState.toggle_sort` and `visible_bounds`.

## Charts and progress

```blood
marrow.sparkline(mut v, values)                  // [u64], 8 levels
marrow.area_chart(mut v, "area", values, 5)     // 5 rows tall
marrow.bar_row(mut v, "CPU", 42, 100, 16)       // label, value, max, bar cells
marrow.progress(mut v, permille)                 // 0..=1000
marrow.progress_percent(mut v, 60)               // 0..=100
marrow.progress_tone(mut v, permille, marrow.Tone.Ok)
marrow.spinner(mut v, frame)                     // frame = v.now()/120_000_000
marrow.spinner_label(mut v, "sp", frame, "working")
```

Charts are text-glyph based, so they work on every terminal and appear in
headless snapshots.

## Command palette

```blood
let palette = marrow.PaletteState.new()
let items = [ marrow.PaletteItem { id: "open", title: "Open", hint: "o" }, ... ]

// open:
marrow.PaletteState.open_palette(mut s.palette)

// key handler, before other keys while open:
let out = marrow.PaletteState.handle_key(mut s.palette, ev, items)
match out { .Submit { index } => run_command(mut s, index), .Cancel => {}, _ => {} }

// view, usually last child of the screen:
marrow.command_palette(mut v, "palette", items, mut s.palette,
    { i => Msg.PalettePick { i: i } }, Msg.ClosePalette)
```

Filtering uses Blood's `fuzzy` matcher. `PaletteOutcome` is
`None | Changed | Submit { index } | Cancel`.

## Keys

```blood
marrow.nav(ev)                  // Nav.Up/Down/.../Confirm/Cancel/Tab/...
marrow.is_quit_key(ev)          // plain q
marrow.is_interrupt(ev)         // Ctrl-C
marrow.is_char(ev, 113)         // exact unmodified code point
marrow.is_key(ev, code, mods)
marrow.key_code(ev)             // Option<u32>
marrow.key_mods(ev)             // u8
marrow.is_left_click(ev)
```

## Theming

marrow defaults to the **oxblood & crimson** `Marrow` theme (`Config.theme:
ThemePreset = .Marrow`), with `Dark` and `Light` presets built in. Low-color
terminals automatically fall back to a readable dark palette.

```blood
let marrow_th = marrow.theme_marrow()            // default oxblood & crimson
let dark      = marrow.theme_dark()
let light     = marrow.theme_light()
let custom    = marrow.with_accent(move marrow_th, tui.Color.hex(0xff5577))
let fg        = marrow.contrast_on(bg, fallback)
```

Select a preset at startup via `marrow.Config`:

```blood
marrow.Config { title: "my app", theme: .Marrow }  // .Marrow | .Dark | .Light
```

Components read `v.theme()` automatically. To restyle a subtree, use
`tui.View.with_theme(mut v, theme, { v => ... })`. Prefer semantic tokens over
raw colors so dark/light and low-color terminals stay correct.

## Mixing with raw `tui`

marrow does not wrap the renderer. Any `tui`/`tui.kit`/`terminal` API can be
used alongside marrow components in the same `View<Msg>`. See the vendored
signature DB (`.opencode/skills/blood/pkg.sig`) and the upstream
`tui/INTERFACE.md` rules copied into the Blood skill references.
