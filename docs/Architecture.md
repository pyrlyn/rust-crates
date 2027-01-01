---
title: Architecture
tags:
  - rust-crates
  - architecture
---

# Architecture

The repository is one Cargo workspace (`resolver = "2"`) whose members are independent
libraries and a few binaries. There is no application here and no shared runtime: a consumer
picks single crates. The architecture is therefore about three things: how the crates group,
which few of them depend on each other, and how a change travels from a commit to a release.

## Layout

```text
Cargo.toml            workspace members, [workspace.dependencies] for plugwright
rust/<crate>/         one crate per directory (src, tests, README, own plan files)
rust/plugwright/      the plugwright family: crates/, examples/, design.md, research.md
packages/swift/       the Swift package Injecta (outside the Cargo workspace)
.github/workflows/    ci, ci-command, bump, release, publish-crates (generated from ci/cue)
ci/cue/               the source of the generated workflows
scripts/              release helper scripts and their tests
```

All crates share one `Cargo.lock` and one pinned toolchain. Two nested workspaces are excluded
and keep their own lockfile: `rust/injecta/bench` (benchmarks) and
`rust/plugwright/crates/plugwright-wasmer` (wasmer and wasmtime pin incompatible
`cranelift-codegen` versions).

## Groups

The groups are a reading aid; [[Modules]] lists every crate with a one-line purpose.

| Group | Crates |
| --- | --- |
| Files and paths | [[app-home]], [[atomic-replace]], [[file-backup]], [[fs-kit]], [[change-preview]] |
| Change-scoped checks | [[git-changed-paths]], [[path-gates]], [[cargo-changed-packages]], [[scoped-check]], [[workspace-graph]], [[crates-test-support]] |
| Build and CI tooling | [[target-prune]], [[sccache-r2]], [[abi-drift]], [[cargo-profile-check]] |
| Terminal output, text and images | [[operation-icons]], [[shell-completions]], [[text-sanitize]], [[gettext-catalog]], [[d2-render]], [[rgba-png]] |
| Configuration, secrets, telemetry and storage | [[config-schema]], [[keychain-secret]], [[telemetry-setup]], [[sqlite-change-feed]] |
| LLM agent stack | [[llm-wire]], [[llm-http]], [[llm-wire-anthropic]], [[llm-wire-openai]], [[llm-catalog]], [[agent-loop]], [[agent-ext]], [[agent-host-config]], [[mcp-client-host]], [[perm-rules]], [[shell-classify]], [[proc-sandbox]], [[speech-capture]], [[llm-testkit]] |
| Local services | [[owner-listener]] |
| Dependency injection | [[injecta]], [[injecta-macros]], [[injecta-swift]] |
| Plugins | [[plugwright]], [[wasm-plugin-host]] |
| Concurrency | [[lockstep]] (ordered locks, lock-free queue and stack; the run-time detector is planned) |

## Dependencies between workspace crates

Most crates depend on no other workspace crate. These are all the edges between the crates
directly under `rust/`, read from their `Cargo.toml` files (an arrow points from a crate to
the crate it depends on):

```mermaid
graph LR
    scoped-check --> git-changed-paths
    scoped-check --> path-gates
    scoped-check --> cargo-changed-packages
    agent-host-config --> file-backup
    agent-loop --> llm-wire
    llm-catalog --> llm-wire
    llm-http --> llm-wire
    llm-wire-anthropic --> llm-wire
    llm-wire-anthropic --> llm-http
    llm-wire-openai --> llm-wire
    llm-wire-openai --> llm-http
    llm-testkit --> llm-http
    injecta --> injecta-macros
    plugwright-build --> fs-kit
```

`injecta` depends on `injecta-macros` with an exact version (`=0.1.0`) through its default
`macros` feature. The edges inside the plugwright family are in [[plugwright#Layering]].
[[crates-test-support]] is a dev-dependency of the first three change-scoped crates and of nothing
else.

### Change-scoped checks

[[scoped-check]] is the only binary that composes other workspace crates:

```mermaid
flowchart LR
    A[git working tree] -->|git-changed-paths| B[changed paths]
    B -->|path-gates| C[selected gates]
    B -->|cargo-changed-packages| D[affected packages]
    C --> E[scoped-check plan]
    D --> E
    E --> F[scoped-check run: one command per gate]
```

The three libraries share one fail-safe direction, stated in their docs: when the answer is
uncertain they report an error or select everything, never "nothing changed".

### LLM agent stack

[[llm-wire]] defines the provider contract and has no wire format and no I/O.
[[llm-http]] adds the HTTP plumbing. Each wire crate ([[llm-wire-anthropic]],
[[llm-wire-openai]]) is a pure request translator, a pure SSE-to-event state machine and a
thin client that implements `llm_wire::Provider`. [[agent-loop]] runs turns against any
`Provider` and reaches everything else through traits (`Tools`, `Approvals`, `Context`,
`EventSink`).

The other crates of the group are independent building blocks a host wires into those traits
itself: [[perm-rules]] and [[shell-classify]] for an approval gate, [[proc-sandbox]] for
running commands, [[agent-ext]] for skills and hooks, [[mcp-client-host]] for MCP servers,
[[llm-catalog]] for model data. None of them depends on [[agent-loop]].

```mermaid
graph TD
    loop[agent-loop] -->|Provider trait| wire[llm-wire]
    anth[llm-wire-anthropic] --> wire
    oai[llm-wire-openai] --> wire
    anth --> http[llm-http]
    oai --> http
    http --> wire
    cat[llm-catalog] --> wire
```

### Plugins

Two crates host plugins. [[wasm-plugin-host]] runs extism modules on a worker thread per
plugin. [[plugwright]] is the larger system: native and Wasm plugins from one manifest, built
and cached by the host, with process isolation as the default for native code. Its design
document, [[rust/plugwright/design|design.md]], holds the architecture diagram, the decisions
D1 to D27 with their reasons, and the security model.

## Design conventions

These hold across the workspace and are visible in the manifests and crate docs:

- **One job per crate, few dependencies.** Several crates have no dependencies at all
  ([[app-home]], [[text-sanitize]], [[sccache-r2]]).
- **No unsafe code by default.** Almost every crate sets `unsafe_code = "forbid"` in
  `[lints.rust]`; [[owner-listener]] and [[proc-sandbox]] set `deny`, and the plugwright
  crates deny `unsafe_op_in_unsafe_fn`.
- **No panics on untrusted input.** The agent-stack crates deny `unwrap_used`, `expect_used`
  and `panic` in clippy.
- **Fail open for extensions, fail safe for checks.** A broken skill, hook, MCP server or
  plugin is reported and skipped ([[agent-ext]], [[mcp-client-host]], [[wasm-plugin-host]]);
  an uncertain change set selects every gate ([[path-gates]]).
- **Injected environment.** Resolvers take a variable lookup so tests do not read or change the
  process environment ([[app-home]], [[sccache-r2]], [[keychain-secret]]).
- **Optional heavy dependencies behind features.** Examples: `otlp` in [[telemetry-setup]],
  `keyring` / `reqwest` / `sse` in [[llm-http]], `cli` / `png` / `tui` in [[d2-render]].

## From commit to release

```mermaid
flowchart TD
    PR[pull request] --> CI[ci.yml: linters and scans, then Linux tests, then macOS and Windows]
    PR --> DRY[publish-crates.yml: dry run]
    CI --> MAIN[main]
    MAIN --> BUMP[bump.yml for one crate]
    BUMP --> VPR[version pull request, merged when checks are green]
    VPR --> TAG[tag crate-vX.Y.Z and draft release]
    TAG --> REL[release.yml: gate again, cargo publish, publish the draft]
```

Details and commands are in [[Build#Release]].
