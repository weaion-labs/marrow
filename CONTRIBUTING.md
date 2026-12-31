# Contributing to marrow

Thanks for helping improve marrow. This project is a Blood TUI toolkit built on
Blood's first-party `tui` and `terminal` packages.

## Prerequisites

- Blood **0.0.25** (the workspace pins this version in `workspace.blood`).
  Install from <https://github.com/anomalyco/blood/releases/tag/v0.0.25>.
- Clang 16 or newer for linking.
- Linux or macOS. Windows follows Blood's experimental support.

Blood is pre-alpha and breaks compatibility before 1.0, so please do not assume
newer online docs match this checkout. The exact local API is in
`.opencode/skills/blood/pkg.sig` and via `blood show <symbol>`.

## Setup

```sh
git clone git@github.com:weaion-labs/marrow.git
cd marrow
blood pkg lock
blood test
```

## The change loop

```sh
blood test                 # fast inner loop (reached tests only)
blood check                # full type/ownership/capability check
blood lint                 # style and soundness lints
blood build counter.main   # compile an example binary
blood build showcase.main
```

Run the full gate before opening a pull request:

```sh
blood test && blood check && blood lint
blood build counter.main && blood build showcase.main
```

CI runs the same commands on Linux.

## Project conventions

- All library code lives in `marrow/` under `namespace marrow`, one concern per
  file. Examples are separate workspace members in `examples/`.
- Components are free functions taking `mut v: tui.View<Msg>` first. Do not add
  methods onto upstream `tui` types.
- Use the open/close pattern for container widgets:
  `let g = v.open_col_keyed(key, box); defer v.end(move g); body(mut v)`.
- Prefer semantic theme tokens from `v.theme()` over hard-coded colors.
- Give stateful or dynamically reordered widgets stable keys; use
  `v.indexed(i)` for repeated children.
- Keep `view` repeatable: it may run several times per frame. No I/O, clocks or
  one-shot consumption in a view.
- Blood syntax gotchas and the exact 0.0.25 API are documented in
  `AGENTS.md` and the vendored `blood` skill.

## Adding a component

1. Add the function in the relevant `marrow/*.blood` file.
2. Add a headless test in a sibling `*_tests.blood` using `tui.TestApp`.
3. Assert visible text and, for interactive widgets, route
   `app.press`/`app.click` message indices through the real `update`.
4. Add it to `docs/components.md` and, if it is a major feature, the README.
5. Run the gate above.

## Tests and performance

- Tests must not require a real TTY. Use `tui.TestApp`.
- For performance-sensitive changes, run `blood bench -k bench_` and include
  before/after median numbers in the PR when relevant.
- Do not claim zero-allocation frames for full user views that build strings or
  vectors. Use the warm-frame budget test in `marrow/perf_tests.blood` to catch
  unbounded allocation growth.

## Commits and pull requests

- Use focused commits with imperative messages.
- Do not commit secrets, `target/`, `.blood/`, or large build artifacts.
- Keep generated/vendored content (`.opencode/skills/blood`) in sync with the
  pinned Blood version only in dedicated upgrade commits.

## Code of conduct

Be kind and constructive. By contributing you agree that your contributions are
licensed under the MIT License.
