---
name: marrow
description: Build, extend, test or debug a terminal UI app or component with the marrow Blood TUI toolkit. Use for `.blood` files that import the `marrow` package, for `marrow.run`, views, widgets, themes, forms, lists/tables, charts, command palettes, overlays, or headless TUI tests. Assumes Blood 0.0.25; read the `blood` skill first for language rules.
---

# marrow

`marrow` is an ergonomic, batteries-included TUI framework for Blood, layered on
the first-party retained `tui` + `terminal` packages. It gives you a one-call
app runner, semantic theming, 40+ components, a fuzzy command palette, and an
agent-friendly headless inspector.

> Blood is pre-alpha. This skill matches the workspace pin **0.0.25**. For any
> signature, trust `.opencode/skills/blood/pkg.sig` and `blood show <sym>` over
> newer online docs.

## 30-second app

`package.blood` (workspace member; the library's own Dep edges carry tui/terminal):

```blood
Package {
    name: "myapp"
    version: "0.1.0"
    entry: "myapp.main"
    ffi: Ffi {}
    deps: [ Dep { name: "marrow", caps: [.Env], allow_ffi: true } ]
}
```

`main.blood`:

```blood
namespace myapp

@derive(Copy) enum Msg { Inc, Quit }
@derive(Copy) struct State { n: u64 }

fn view(s: State, mut v: tui.View<Msg>) {
    marrow.screen(mut v) { mut v =>
        marrow.center(mut v) { mut v =>
            marrow.card(mut v, "card") { mut v =>
                v.text("Count ${s.n}", bold: true)
                marrow.button_primary(mut v, "inc", "+1", .Inc)
                marrow.key_hints(mut v, "h", [ marrow.Hint { key: "q", label: "quit" } ])
            }
        }
    }
}

fn update(mut s: State, move m: Msg) -> tui.Action {
    match m { .Inc => { s.n += 1; .Redraw } .Quit => .Quit }
}

fn key(mut s: State, ev: terminal.Event, _b: [u8]) -> tui.Action {
    if marrow.is_quit_key(ev) { return .Quit }
    .None
}

pub fn main() -> u8 {
    provide { std.sys.Host, std.os.Libc, std.os.ExitCleanup,
              terminal.HostSys, terminal.TermWakeCtlSys } {
        let state = State { n: 0 }
        marrow.run(mut state, marrow.Config { title: "myapp" },
            { mut s, mut v => view(s, mut v) },
            { mut s, move m => update(mut s, m) },
            { mut s, ev, b => key(mut s, ev, b) })
    }
}
```

Run from the workspace root: `blood run myapp.main` (or `blood build myapp.main -o app`).

## The Elm-ish loop

- **State** is one struct. It may contain `tui.TextInputState`,
  `marrow.ListState`, `marrow.PaletteState`, `marrow.ToastState`,
  `tui.kit.TableState` and `Vec<...>`; all are structurally `Storable`.
- **View** is a pure `(State, mut View<Msg>) -> ()` description. It may run
  several times per frame (focus/hover settle), so keep it repeatable.
- **Update** `(mut State, move Msg) -> tui.Action` returns `.Redraw`, `.None`,
  or `.Quit`.
- **Key handler** `(mut State, terminal.Event, [u8]) -> tui.Action` gets events
  no widget consumed. Widget keys (Tab focus, Enter/Space on buttons, mouse) are
  handled for you.

`marrow.run` owns the `Runtime`, capability detection, wake channel and inbox.
The `main` `provide` block is mandatory (only a program root may grant `Host`).

## Component map (all in namespace `marrow`)

- **Shell/layout:** `screen`, `center`, `grow`, `vstack`, `hstack`, `padded`,
  `padded_xy`, `sidebar`, `scroll_area`, `spring`.
- **Chrome/text:** `header`, `header_sub`, `divider`, `status_bar`, `key_hints`
  (+ `Hint`), `badge`, `pill`, `alert`, `stat`, `spinner`, `spinner_label`,
  `progress`, `progress_percent`, `progress_tone`.
- **Containers:** `card`, `panel`, `modal`, `confirm` (+ `confirm` Msgs).
- **Controls:** `button_primary`, `button_danger`, `button_ghost`, `checkbox`,
  `toggle`, `radio`, `segmented`, `tabs_bar`.
- **Inputs:** `text_field`, `labeled_field`, `search_bar`, `feed_input`,
  `event_key`.
- **Lists/data:** `ListState` (`new/select/next/prev/first/last/handle_key`),
  `select_list`, `data_table`, `table_state`, `table_key`.
- **Charts:** `sparkline`, `area_chart`, `bar_row`.
- **Feedback:** `Toast`/`ToastState` (`new/push/dismiss_last/clear`),
  `toast_stack`.
- **Palette:** `PaletteItem`, `PaletteState` (`new/open_palette/close_palette/
  filtered/handle_key`), `PaletteOutcome`, `command_palette`.
- **Keys:** `nav` -> `Nav`, `is_key`, `is_char`, `is_quit_key`, `is_interrupt`,
  `key_code`, `key_mods`, `is_left_click`.
- **Theme:** `theme_dark/light`, `theme_dark_for/light_for`, `with_accent`,
  `contrast_on`, `Tone` + `tone_ink/tone_surface/tone_glyph`.
- **Inspection:** `inspect_nodes`, `inspect_json`, `inspect_tree`, `snapshot`,
  `snapshot_ansi`, `snapshot_diff`, `NodeInfo`.

For exact parameters: `blood show marrow.<name>` or grep `marrow/*.blood`.

## Stateful patterns

### Text field

```blood
let input = tui.TextInputState.single_line().with_text("")
// view:
marrow.labeled_field(mut v, "f", "Name", mut s.input, "type...")
// key handler (when the field owns keys):
let action = marrow.feed_input(mut s.input, ev)   // .Changed/.Submit/.Cancel
```

### Select list

Store `list: marrow.ListState`. View:

```blood
marrow.select_list(mut v, "menu", items, s.list, { i => Msg.Pick { i: i } })
```

Keys: `marrow.ListState.handle_key(mut s.list, ev, items.len(), 8)`.

### Table

Store `table: tui.kit.TableState` (or `marrow.table_state()`). View:

```blood
marrow.data_table(mut v, "t", headers, rows, s.table, 10)
```

Keys: `marrow.table_key(mut s.table, ev, rows.len(), 10)`. Rows are windowed.

### Command palette

Store `palette: marrow.PaletteState`. Open with
`PaletteState.open_palette(mut s.palette)`. In the key handler, **before** other
keys when `s.palette.open`:

```blood
let out = marrow.PaletteState.handle_key(mut s.palette, ev, items)
match out { .Submit { index } => apply(mut s, index), .Cancel => {}, _ => {} }
return .Redraw
```

View (usually last child of the screen):

```blood
marrow.command_palette(mut v, "pal", items, mut s.palette,
    { i => Msg.PalettePick { i: i } }, Msg.ClosePalette)
```

### Toasts

```blood
marrow.ToastState.push(mut s.toasts, marrow.Tone.Ok, "Saved")
marrow.toast_stack(mut v, "toasts", s.toasts.items)
```

## Styling rules

- Read tokens from `let th = v.theme()`; use `th.accent/ok/warn/danger/link`,
  `th.text/title/quiet/faint`, `th.base/sunken/raised/overlay/selected`,
  `th.border/border_focus`.
- Prefer flat named options and `.{ field: value, ..base }` spread.
- Repeated/conditional interactive children need stable keys or `v.indexed(i)`.
- Do not hard-code colors except inside `contrast_on`/chart helpers.

## Hard-won pitfalls (0.0.25)

- No `let mut`; no `;`; no `/* */`.
- `Vec.with_capacity<T>(n)` (one colon), not `::<T>`.
- Pass `mut state` at call sites for `mut` params and `move x` for ownership.
- A view runs multiple times per frame: no I/O, no randomness that changes
  layout, no consuming one-shot state.
- `TextInputState` is mutated during draw for scroll/caret caches; that is
  expected.
- Big data must be windowed (`data_table`, `tui.VList`); `select_list` renders
  all rows and is for menus, not 10k rows.
- Only `main`/`test` roots may `provide` host services. Library fns use `needs`.

## Verify before finishing

```sh
blood test && blood check && blood lint
blood build counter.main showcase.main
```

For component work, add a headless test (see the `marrow-testing` skill) and,
when changing rendering, run `blood bench -k bench_`.
