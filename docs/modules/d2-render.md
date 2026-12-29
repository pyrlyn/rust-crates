---
title: d2-render
tags:
  - rust-crates
  - module
---

# d2-render

Renders D2 diagrams from Rust. By default it renders in-process with a pure-Rust port of a subset of D2; the `cli` feature renders through the `d2` executable instead.

| | |
| --- | --- |
| Path | [`rust/d2-render`](../../rust/d2-render) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2021 |
| Minimum Rust | 1.86 |
| License | MIT AND MPL-2.0 |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Renderer`: `Renderer::new()` (native backend), `Renderer::cli()` and `Renderer::with_binary(path)` (feature `cli`), `options(RenderOptions)`, `render_file`, `render_str`, `render_file_report`.
- `Format`, `Layout`, `RenderOptions`, `RenderReport`.
- `Backend` trait with `NativeBackend` and `CliBackend`; `D2_BIN_ENV` is `D2_BIN`.
- `Error` and `Diagnostic` (file, line, column); `parse_stderr`.
- `SvgInfo`, `SvgElement`, `ElementKind`: size, `viewBox` and the keys of shapes and connections in a rendered SVG.
- Module `fresh`: `source_hash`, `write_stamp`, `read_stamp`, `Freshness`, `StaleOutput` for finding and re-rendering outdated outputs.
- Feature modules: `tui` (ratatui widget), `web` (HTML embedding helpers), `watch` (debounced re-render on change).

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `native` | yes | no extra dependencies |
| `cli` | no | no extra dependencies |
| `png` | no | `native`, `dep:resvg` |
| `tui` | no | `dep:ratatui` |
| `web` | no | no extra dependencies |
| `watch` | no | `dep:notify`, `dep:notify-debouncer-mini` |
| `full` | no | `native`, `cli`, `png`, `tui`, `web`, `watch` |

## Behavior and limits

- The native backend reports D2 features it does not draw as warnings in the `RenderReport`.
- Examples are in `examples/` (`basic`, `cli`, `native`, `png`, `tui_report`, `web_page`, `watch`), each gated by the feature it needs.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `notify`, `notify-debouncer-mini`, `ratatui`, `resvg`, `sha2`, `tempfile`.

## Source and tests

- [`src/`](../../rust/d2-render/src): `backend.rs`, `cli.rs`, `diagnostic.rs`, `error.rs`, `fresh.rs`, `lib.rs`, `native`, `options.rs`, `renderer.rs`, `report.rs`, `svg.rs`, `tui.rs`, `watch.rs`, `web.rs`.
- [`tests/`](../../rust/d2-render/tests): integration tests.
- [`examples/`](../../rust/d2-render/examples): runnable examples.
- Crate README: [`rust/d2-render/README.md`](../../rust/d2-render/README.md).

Back to [[Modules]].
