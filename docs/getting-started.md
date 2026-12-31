# Getting started with marrow

marrow is a Blood library. You need the Blood toolchain and a terminal
(macOS/Linux; Windows support follows Blood's experimental status).

## 1. Install Blood 0.0.25

This repository is tested against **Blood 0.0.25** and pins it in
`workspace.blood`. Install the matching release from
<https://github.com/anomalyco/blood/releases/tag/v0.0.25> or use the installer
from the Blood README, then verify:

```sh
blood --version    # blood 0.0.25 (...)
```

You also need Clang 16+ for linking.

## 2. Clone and run the examples

Clone the repository and enter the **workspace root** (the folder that contains
`workspace.blood`). Do not `cd marrow` again: that nested `marrow/` folder is the
library package itself.

```sh
git clone https://github.com/weaion-labs/marrow.git
cd marrow
blood test                 # builds deps and runs all headless tests
blood run counter.main     # minimal counter
blood run showcase.main    # full component showcase
```

The first build fetches and verifies the `tui`, `terminal`, `ui.tokens`,
`ui.doc` and `fuzzy` packages and writes the workspace `package.lock`.

Controls in the showcase:

- `1`-`4` switch tabs (unless a text field is focused).
- `/` opens the fuzzy command palette; type to filter, `↑/↓` to move, `Enter`
  to run, `Esc` to close.
- On the **Controls** tab: arrows move the list, `+/-` change volume.
- On the **Data** tab: `↑/↓`, `j/k`, PageUp/PageDown, Home/End navigate the table.
- On the **Forms** tab: type, `Enter` greets, `Esc` returns to Overview.
- `a` opens About, `x` opens a confirm dialog, `q` quits (outside text fields).

## 3. Create your own app in this workspace

Create `examples/myapp/package.blood`:

```blood
Package {
    name: "myapp"
    version: "0.1.0"
    entry: "myapp.main"
    ffi: Ffi {}
    deps: [ Dep { name: "marrow", caps: [.Env], allow_ffi: true } ]
}
```

`workspace.blood` already globs `examples/*`, so no edit is needed. Create
`examples/myapp/main.blood` using the skeleton in the README or the
`marrow` agent skill. Then:

```sh
blood pkg lock
blood run myapp.main
```

Workspace members resolve `marrow` by name from the workspace; the library's
own dependency edges already carry the `tui`/`terminal` capabilities, so no
extra `grants` are required inside this workspace.

## 4. Use marrow from a standalone project

Blood has no central registry. Depend on the Git repository; because the library
lives in the `marrow/` subfolder, select that path:

```sh
blood pkg add github:weaion-labs/marrow --path marrow --branch main --caps Env --allow-ffi
blood pkg lock
```

Once `v0.1.0` is tagged, pin it with
`blood pkg add github:weaion-labs/marrow@v0.1.0 --path marrow ...` (or use
`tag: "v0.1.0"` in the `.Git` source). A standalone app's `package.blood` may
also need the transitive grant printed by the `blood pkg add ... --dry-run`
output for the `terminal` FFI leaf. If the repository is private, configure git
credentials with access to the org.

## 5. The development loop

Blood is optimized for a tight edit/test loop:

```sh
blood test -k my_test     # compile + run reached tests (skip check/lint while iterating)
blood check               # full type/ownership/capability check
blood lint                # style + soundness
blood build myapp.main    # produce a binary
blood bench -k bench_     # throughput
```

`blood test` caches aggressively and only runs tests reachable from your edit.
Run the full `blood test && blood check && blood lint` before committing.

## 6. Mental model

1. One **State** value describes the whole application.
2. A **view** function maps state to a tree of marrow/`tui` components.
3. Widgets emit **Msg** values; **update** folds them into state and returns a
   `tui.Action` (`Redraw`/`None`/`Quit`).
4. Keys no widget consumed reach **on_key**, where helper reducers
   (`ListState.handle_key`, `table_key`, `PaletteState.handle_key`,
   `feed_input`) update state.
5. `marrow.run` owns the terminal and render loop.

Read [Component guide](components.md) next, or
[Testing and agents](testing-and-agents.md).

## Troubleshooting

- **Syntax errors mentioning `let mut` or `::<`:** you are reading newer online
  docs. Use the vendored 0.0.25 skill in `.opencode/skills/blood/`.
- **`requires capability .Env`:** add `caps: [.Env]` to the dependency and run
  `blood pkg lock`; for a standalone app add the printed `Grant`.
- **Blank/garbled screen:** use a modern terminal with truecolor and kitty
  keyboard support; marrow falls back gracefully, but multiplexers can alter
  input. Try `TERM=xterm-256color`.
- **Text field does not react:** keys must be forwarded with
  `marrow.feed_input(mut input, ev)` from your key handler.
- **Large list is slow:** use `data_table` (windowed) or `tui.VList` inside
  `scroll_area`; `select_list` renders every row and is meant for menus.
