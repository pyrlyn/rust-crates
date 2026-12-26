---
title: plugwright
tags:
  - rust-crates
  - module
---

# plugwright

Plugin manager for Rust hosts. It builds plugin crates (from a path or a git repository) into
shared or static libraries, caches the artifacts, and loads them natively through `libloading`
(in a sandboxed child process by default, or in-process) or as Wasm on a pluggable engine, behind
one `Plugin` trait.

plugwright is a family of crates under [`rust/plugwright`](../../rust/plugwright). All of them
are members of the root Cargo workspace except `plugwright-wasmer`. Their shared dependency
versions come from `[workspace.dependencies]` in the root
[`Cargo.toml`](../../Cargo.toml), and they inherit the workspace lint
`unsafe_op_in_unsafe_fn = "deny"`.

| | |
| --- | --- |
| Path | [`rust/plugwright`](../../rust/plugwright) |
| Version | 0.1.0 for every crate |
| Edition | 2024 |
| License | MIT OR Apache-2.0 |
| Design | [[rust/plugwright/design\|design.md]]: architecture, decisions D1 to D27, security model |
| Research | [[rust/plugwright/research\|research.md]]: sources and rejected alternatives |

## Crates

| Crate | Minimum Rust | Role |
| --- | --- | --- |
| `plugwright-abi` | 1.89 | Binary contract shared by hosts and plugins: a `#[repr(C)]` native declaration table returned by `plugwright_entry_v1`, and a core-Wasm ABI (`pw_alloc`, `pw_free`, `pw_meta`, `pw_init`, `pw_call`). `ABI_VERSION` is 1. No dependencies. |
| `plugwright-sdk` | 1.89 | Plugin side: `#[plugin]` on an `impl` block, or `trait Plugin` plus `export_plugin!` by hand; `log` and `host::call`. One source builds as `cdylib`, `staticlib` or a `wasm32-unknown-unknown` module. |
| `plugwright-macros` | 1.89 | Procedural macros `#[plugin]` (re-exported by the SDK) and `#[interface]` (re-exported by `plugwright`), sharing one wire convention. |
| `plugwright-core` | 1.89 | Host-side `Plugin` trait, `PluginInfo`, `Release`, `PluginError`, `WasmError`, guest log forwarding, and `Worker` (a thread per plugin with control and event lanes and deadlines). |
| `plugwright-packages` | 1.89 | Installed packages on disk: `package_digest`, versioned staging with `current` / `previous`, development links, `remove`, and discovery over the application's `Manifest`. Depends only on `sha2`. |
| `plugwright-build` | 1.89 | Cargo builder, content-addressed artifact cache, git sources pinned by SHA, static-library relink, build acceleration (`accel`). Uses [[fs-kit]]. |
| `plugwright-native` | 1.89 | In-process loader (`NativePlugin`) with unload verification, and artifact format detection from magic bytes (`format`). |
| `plugwright-sandbox` | 1.89 | The sandbox the runner applies to itself: Seatbelt on macOS, Landlock plus seccomp on Linux, a low-integrity token plus a job object on Windows. `Report::gaps` lists what the platform cannot enforce. |
| `plugwright-trust` | 1.89 | Detached minisign signatures for artifacts and the `TrustPolicy` that decides whether an artifact may load. Signing is behind feature `sign`. |
| `plugwright-isolate` | 1.89 | Child-process isolation (`IsolatedPlugin`): framed protocol over stdin/stdout, the runner, restarts, timeouts, and a shared memory region for large payloads. |
| `plugwright-wasm` | 1.89 | Engine-agnostic Wasm layer: the traits `WasmEngine`, `WasmModule`, `WasmInstance`, and `WasmPlugin`, which holds the ABI glue, limits and trap recovery. Also `HostFunctions` and `ModuleCache`. |
| `plugwright-wasmtime` | 1.96 | wasmtime engine adapter: fuel, epoch-based timeout, memory limiter, stack limit. |
| `plugwright-wasmi` | 1.89 | wasmi engine adapter: fuel, memory limit, and a timeout enforced between resumable fuel slices. |
| `plugwright-extism` | 1.96 | extism modules as a `Plugin`: host functions through `HostEnv`, a memory cap, a per-call budget, opt-in WASI through `Wasi`. Feature `pulley`. |
| `plugwright-loader` | 1.96 | Loading without a manifest: `NativeLoader`, `WasmLoader` (feature `wasm`) and `Loader` over both, which picks by the file's magic bytes. Features `wasmtime` and `wasmi` are on by default. |
| `plugwright` | 1.96 | The facade: manifest (`plugwright.toml`), lockfile (`plugwright.lock`), `PluginManager`, `#[interface]` clients, file watching (`watch`), and re-exports of every layer. |
| `plugwright-runner` | 1.89 | Small binary: the out-of-process runner for hosts that cannot re-exec themselves. |
| `cargo-plugwright` | 1.96 | The `cargo plugwright` subcommand. |
| `plugwright-wasmer` | 1.96 | wasmer engine adapter. Outside the workspace, with its own `Cargo.lock`, and `publish = false`. |

`plugwright-wasmer` stays outside the workspace because wasmer 7.5 pins
`cranelift-codegen =0.136.0` while wasmtime 49 needs `^0.136.2`; the root `Cargo.toml` lists it
under `exclude`.

## Layering

The main dependency edges between the crates, from their `Cargo.toml` files:

```mermaid
graph TD
    abi[plugwright-abi] --> core[plugwright-core]
    abi --> sdk[plugwright-sdk]
    macros[plugwright-macros] --> sdk
    core --> build[plugwright-build]
    core --> native[plugwright-native]
    core --> wasm[plugwright-wasm]
    core --> trust[plugwright-trust]
    core --> extism[plugwright-extism]
    sandbox[plugwright-sandbox] --> isolate[plugwright-isolate]
    native --> isolate
    wasm --> wasmtime[plugwright-wasmtime]
    wasm --> wasmi[plugwright-wasmi]
    build --> loader[plugwright-loader]
    native --> loader
    wasmtime --> loader
    wasmi --> loader
    loader --> facade[plugwright]
    isolate --> facade
    trust --> facade
    macros --> facade
    facade --> cargo[cargo-plugwright]
    isolate --> runner[plugwright-runner]
```

An arrow points from a crate to a crate that depends on it. `plugwright-packages` stands alone.

## Entry points

- Host with a manifest: `PluginManager::from_manifest(path)`, then `load_all`, `call`,
  `reload`, `unload` (returns a `Release` that says whether the code really left). A host that
  uses isolated plugins calls `plugwright::maybe_run_runner()` first, because the runner is the
  same executable re-launched.
- Host without a manifest: `Loader::new(cache_dir)`, then `open(path)` for a built artifact or
  `load(crate_dir)` to build and load a crate.
- Typed calls: `#[interface]` on a trait generates a client over anything that implements
  `Invoke`.
- Plugin author: `#[plugwright_sdk::plugin]` on an `impl` block.
- Command line: `cargo plugwright [--manifest PATH] [-v] build | list | call | methods | gc |
  doctor`, and `cargo plugwright lib | wasm | plugin CRATE`, which need no manifest.

## Examples and tasks

| Path | What |
| --- | --- |
| [`examples/native-hello`](../../rust/plugwright/examples/native-hello) | Native plugin (`cdylib`). |
| [`examples/static-hello`](../../rust/plugwright/examples/static-hello) | The same contract as a `staticlib`, relinked by the host. |
| [`examples/wasm-hello`](../../rust/plugwright/examples/wasm-hello) | Wasm plugin. |
| [`examples/host`](../../rust/plugwright/examples/host) | `plugwright-host` demo, end-to-end tests and the `perf` benchmark. |

[`rust/plugwright/mise.toml`](../../rust/plugwright/mise.toml) defines the tasks `check`,
`test`, `demo`, `doctor`, `install`, `test-wasmer` and `perf`; they run from
`rust/plugwright`. See [[Build#plugwright tasks]].

## Behavior and limits

- `isolation = "process"` is the default for native plugins; in-process loading is an explicit
  choice (design decision D18).
- Wasm guests of plugwright's own ABI get no WASI. They can call only the named host functions
  the embedder registers (D13). extism guests are a separate path through `plugwright-extism`
  (D27).
- Artifact kinds are decided by magic bytes, never by file extension (D19).
- On Windows the sandbox does not restrict reads or network access; the sandbox crate documents
  this as a gap.
- Release order between the crates is fixed by their dependencies; the root
  [`README.md`](../../README.md) lists it under "Release order".

## Source and docs

- Family README: [`rust/plugwright/README.md`](../../rust/plugwright/README.md).
- Facade README, with the manifest format: [`rust/plugwright/crates/plugwright/README.md`](../../rust/plugwright/crates/plugwright/README.md).
- Plan files: [`plan.md`](../../rust/plugwright/plan.md), [`done.md`](../../rust/plugwright/done.md),
  [`toolchain.md`](../../rust/plugwright/toolchain.md).
- Related crate: [[wasm-plugin-host]], the earlier extism host.

Back to [[Modules]].
