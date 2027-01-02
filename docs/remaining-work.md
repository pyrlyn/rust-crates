---
title: Remaining work
tags:
  - rust-crates
  - reference
---

# Remaining work

As of 2026-12-31 the crates listed in [[Modules]] are developed here and most have a first version
on crates.io. No crate can be released at the moment, and that holds up everything that waits for a
publication. The plan files stay the record of detail: [plan.md](../plan.md),
[roadmap.md](../roadmap.md) and the plan of each crate.

## P1: blocks the next release or keeps main red

- [ ] **Repair the release path.** No crate can be published: `bump.yml`, `release.yml` and
  `publish-crates.yml` are disabled since 2026-10-26, and they call shared workflows that no longer
  exist. Done when the three workflows run without the removed shared workflows and are enabled; a
  dry run for one crate changes only that crate; `shell-completions` 0.1.1 is on crates.io under MIT
  (T36); the failed release in [#64](https://github.com/pyrlyn/rust-crates/issues/64) is explained
  and the issue closed. Depends on: publishing credentials. Source: [[Build]],
  [#64](https://github.com/pyrlyn/rust-crates/issues/64).
- [ ] **Get the macOS checks to run again.** The newest commit on `main` is red, because the macOS
  job never got a runner and was cancelled. Done when the check run finishes green on the head of
  `main`, macOS included. Depends on: an available macOS runner. Source:
  [run 52770511908](https://github.com/pyrlyn/rust-crates/actions/runs/52770511908).

## P2: planned scope

- [ ] **Correct crate metadata before the next publication (T10).** Manifests name the old
  repository, licenses are mixed, and the name of one crate is taken. Done when `repository` fields
  and README badges say `pyrlyn/rust-crates`; the license of each crate is a recorded choice;
  `wasm-plugin-host` has a free name, or is marked `publish = false`. Depends on: a license
  decision. Source: [plan.md, T10](../plan.md),
  [wasm_plugin_host on crates.io](https://crates.io/crates/wasm_plugin_host).
- [ ] **Finish the audit tasks (T5 to T9).** Small fixes to the change-scoped check crates, left
  from the October audit. Done when T5: a missing directory and a failed path lookup get their own
  errors; T6: `scoped-check` uses the public `git_changed_paths::toplevel`; T7: the shared test
  fixtures live in one place; T8: the config text is parsed once; T9: a gate that can never run is
  reported, and ignored paths are shown. Source: [plan.md, T5 to T9](../plan.md).
- [ ] **Build directory engine and buildx (T50 to T54).** Move the engine that shrinks Cargo target
  directories into a shared crate, and add a `buildx` command on top. Done when T50.1 to T50.9:
  `build-dir-kit` holds the engine with its tests; T51 to T53: `buildx build`, `clean` and `install`
  work; T54: swarfr uses the shared crate. Depends on: access to the swarfr sources; T54 needs a
  change in that repository. Source: [plan.md, T50 to T54](../plan.md),
  [research.md](../research.md).
- [ ] **First publication of injecta (P0-1 to P0-4).** `injecta-macros` is on crates.io, but
  `injecta` itself is not. Done when P0-1: metadata, publish order and license are settled; P0-2: CI
  checks the minimum Rust version and `no_std`; P0-3: a factory cycle fails with a clear message;
  P0-4: cycle and type errors name the types involved; `injecta` is on crates.io. Depends on: the
  release path. Source: [injecta todo.md](../rust/injecta/todo.md).
- [ ] **Implement lockstep (T2 to T9).** The crate that should prevent deadlocks is a skeleton. Done
  when T2, T3: locks with levels check their global order; T6: a runtime detector reports a violated
  order; T4, T5: lock-free structures and detection of outside locks exist; T7 to T9: model tests,
  deadlock scenarios and examples are in place. Source:
  [lockstep plan.md](../rust/lockstep/plan.md), [[lockstep]].
- [ ] **Shared filesystem and daemon crates (T14 to T19, T20.3).** `path-within`, `lock-file`, the
  rest of `dir-ops`, `daemon-core`, `local-endpoint` and `login-service`, plus the host functions of
  `wasm-plugin-host`, replace copies in several tools. Done when each crate exists with tests and is
  published; the tools listed in the roadmap have moved to them. Depends on: the release path.
  Source: [roadmap.md](../roadmap.md), [plan.md, T20.3](../plan.md).

## P3: polish

- [ ] **Open tasks of single crates.** Windows AppContainer for plugwright (T49), the Swift injecta
  tasks (T2, T5, T7, T8, T9) and the adoption of `text-sanitize` and `rgba-png` in other tools. Done
  when each plan file has no open task left. Depends on: publication for the adoption tasks. Source:
  [plugwright](../rust/plugwright/plan.md), [Swift injecta](../packages/swift/injecta/plan.md),
  [text-sanitize](../rust/text-sanitize/plan.md), [rgba-png](../rust/rgba-png/plan.md).

## In progress

- [#137](https://github.com/pyrlyn/rust-crates/issues/137): clippy lints for lockstep, waiting for a
  review.
- [#155](https://github.com/pyrlyn/rust-crates/issues/155): SonarCloud workflow and settings.

## Open on paper, done in the code

- In [plan.md](../plan.md), T13, T21, T22.1, T22.2, T23, T24 and T25 say 90%, but their crates are
  finished and on crates.io.
