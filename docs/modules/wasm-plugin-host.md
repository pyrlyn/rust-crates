---
title: wasm-plugin-host
tags:
  - rust-crates
  - module
---

# wasm-plugin-host

Runs WebAssembly plugins with extism: one worker thread per plugin, a memory cap, per-call deadlines and a control lane served before events. It also defines the package layout for plugins on disk.

| | |
| --- | --- |
| Path | [`rust/wasm-plugin-host`](../../rust/wasm-plugin-host) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | MIT OR Apache-2.0 |
| Publishing | `publish = false`: crates.io has a `wasm_plugin_host` of another project, and treats `-` and `_` as the same |

## Entry points

- `PluginHost::load(wasm, limits, options, env)`, `call(lane, export, input, deadline)`, `call_cap()`, `stop()`, `is_stopped()`.
- `HostEnv`: the trait through which the application supplies its host functions.
- `Options`, `Limits`, `Lane` (`Control`, `Event`), `PluginError`.
- `discover`: `discover`, `load_package`, the `Manifest` trait, `Plugin`, `Source`, `State`, `Discovered`; `MANIFEST_FILE` is `plugin.toml`.
- `layout`: `plugin_dir`, `stage`, `activate`, `link`, `remove`, `read_pointer`, `short`.
- `package_digest(dir)`: SHA-256 over the package tree.

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `pulley` | no | `wasmtime/pulley` |

## Behavior and limits

- Plugins get no WASI and no extism HTTP; everything goes through host functions the application grants. Inputs and outputs are JSON.
- Feature `pulley` runs plugins on wasmtime's Pulley interpreter; CI tests and lints it.
- The plugwright design (decision D27) describes `plugwright-extism` as ported from this crate and replacing it; both are workspace members today. See [[plugwright]].

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `extism`, `serde`, `serde_json`, `sha2`, `thiserror`, `wasmtime`.

## Source and tests

- [`src/`](../../rust/wasm-plugin-host/src): `digest.rs`, `discover.rs`, `error.rs`, `host.rs`, `layout.rs`, `lib.rs`.
- Crate README: [`rust/wasm-plugin-host/README.md`](../../rust/wasm-plugin-host/README.md).
- Changelog: [`rust/wasm-plugin-host/CHANGELOG.md`](../../rust/wasm-plugin-host/CHANGELOG.md).

Back to [[Modules]].
