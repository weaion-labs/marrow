# Changelog

All notable changes to marrow are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). marrow is pre-1.0 and
tracks Blood `0.0.25`; breaking changes may occur in minor releases until
Blood and marrow stabilize.

## [Unreleased]

### Added

- Signature **oxblood & crimson** default theme (`theme_marrow`, `theme_marrow_for`,
  `resolve_theme`, `ThemePreset`) applied automatically by `marrow.run` with
  graceful fallback on low-color terminals.
- Real rendered screenshots of the showcase (Overview, Controls, Data, Command
  Palette) in `docs/assets/` and embedded in the README.
- GitHub Actions CI running `blood test`, `blood check`, `blood lint`, and
  example builds on Blood 0.0.25 / Linux.
- Two warm-frame allocation guards in `marrow/perf_tests.blood`: zero
  allocations for a static tree and a fixed per-frame budget for a rich view.
- `CONTRIBUTING.md` and this changelog.

### Changed

- Documented the measured allocation model (zero for static warm frames,
  bounded for dynamic views) across the README, testing guide and agent skill.
- Corrected clone and standalone-install steps to use the published
  `weaion-labs/marrow` repository and a ref that exists (`main` until `v0.1.0`
  is tagged), and clarified the workspace root versus the nested library folder.
- README uses the live CI status badge.

### Fixed

- CI now runs `blood pkg fetch` before `blood test` so fresh package caches have
  provenance receipts.

## [0.1.0] - 2026-12-31

### Added

- One-call application runner `marrow.run` over the retained `tui` engine,
  with `Config`, capability detection, wake channel and message inbox.
- Semantic theming: dark/light presets, accent override, contrast helper and
  semantic `Tone` tokens.
- Layout helpers: `screen`, `center`, `grow`, `vstack`, `hstack`, `padded`,
  `padded_xy`, `sidebar`, `scroll_area`, `spring`.
- Chrome and display widgets: `header`, `header_sub`, `divider`, `status_bar`,
  `key_hints`, `badge`, `pill`, `alert`, `stat`, `spinner`, `spinner_label`,
  `progress`, `progress_percent`, `progress_tone`.
- Containers and feedback: `card`, `panel`, `modal`, `confirm`,
  `ToastState` and `toast_stack`.
- Controls: primary/danger/ghost buttons, `checkbox`, `toggle`, `radio`,
  `segmented`, `tabs_bar`.
- Inputs: `TextInputState` bridge (`event_key`, `feed_input`), `text_field`,
  `labeled_field`, `search_bar`.
- Data: `ListState` with keyboard navigation and `select_list`; windowed
  `data_table` over `tui.kit.TableState` with `table_state`/`table_key`.
- Charts: `sparkline`, `area_chart`, `bar_row`.
- Fuzzy command palette: `PaletteState`, `PaletteOutcome`,
  `command_palette` and a testable key reducer.
- Agent tooling: `inspect_nodes`, `inspect_json`, `inspect_tree`,
  `snapshot`, `snapshot_ansi`, `snapshot_diff` and the `NodeInfo` schema.
- Keyboard helpers: `Nav`, `nav`, chord/char/click predicates.
- Headless test suite (22 tests), `blood bench` scenarios, and a ratatui 0.29
  comparison harness.
- `counter` and `showcase` example applications, both verified in a PTY.
- Vendored Blood 0.0.25 agent skill plus `marrow` and `marrow-testing` skills.
- Documentation: getting started, components, testing/agents, performance and
  ratatui migration guides.

[Unreleased]: https://github.com/weaion-labs/marrow/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/weaion-labs/marrow/releases/tag/v0.1.0
