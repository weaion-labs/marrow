# marrow package

This directory is the Blood library package `marrow` (`package.blood` plus the
`.blood` sources). The workspace root is one level up and contains the examples,
docs, CI and the authoritative `AGENTS.md`.

## Quick commands (from the workspace root)

```sh
blood test                 # run all headless tests
blood check                # type, ownership and capability check
blood lint                 # style and soundness lints
blood bench -k bench_      # throughput benchmarks
```

## Working in this package

- Every public component is a free function in `namespace marrow` taking
  `mut v: tui.View<Msg>` first. Do not add methods to upstream `tui` types.
- Find the exact 0.0.25 API before guessing:
  - `blood show marrow.<name>` and `blood show tui.View.<name>`
  - `blood map --sig 'marrow.*'`
  - `../.opencode/skills/blood/pkg.sig` and `std.sig`
- Put tests in sibling `*_tests.blood` files using `tui.TestApp`; no real TTY.
- `perf_tests.blood` enforces warm-frame allocation budgets. Run it with
  `blood test -k allocat`.
- Read `../AGENTS.md`, `../CONTRIBUTING.md` and `../docs/components.md` for the
  component patterns, keyed-identity rules and release gate.
