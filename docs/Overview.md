---
title: Overview
tags:
  - rust-crates
  - overview
---

# Overview

This repository is a Cargo workspace of small, focused Rust crates that several applications
share instead of each keeping its own copy. The root README names `ketch`, `rtok` and `scull`
among the consumers; individual crate docs also name cox, aulo, runa, Mailune, swarfr and cofre
as the place a crate was extracted from or first used by.

Each crate does one job: resolve an application's home directory, replace a file atomically,
map changed paths to checks, speak one LLM provider's wire format, confine a child process, and
so on. Crates are versioned and released one at a time. The full list is in [[Modules]]; how
the crates relate is in [[Architecture]].

## Who it is for

- Authors of the consuming applications, who depend on single crates.
- Contributors to this workspace, who add or extract a crate. Most member directories have
  their own `AGENTS.md`, plan files and `justfile`.

## What is in the repository

| Path | What |
| --- | --- |
| [`rust/`](../rust) | The workspace members: 43 crates plus the plugwright family under `rust/plugwright`. |
| [`packages/swift/injecta`](../packages/swift/injecta) | A Swift package, the counterpart of the Rust crate injecta. Not part of the Cargo workspace. |
| [`.github/workflows/`](../.github/workflows) | CI, the release path and selective publishing. CI is generated from [`ci/cue`](../ci/cue). |
| [`scripts/`](../scripts), [`.github/scripts/`](../.github/scripts) | Release helpers and their tests. |
| [`Cargo.toml`](../Cargo.toml) | Workspace members, shared plugwright dependency versions, cargo-workspaces settings. |

## Current state

What exists today, at the commit these notes describe:

- The workspace has 65 members: 43 crates directly under `rust/`, 18 `plugwright` crates and 4
  plugwright examples. Two more Rust workspaces are deliberately excluded and keep their own
  `Cargo.lock`: `rust/injecta/bench` and `rust/plugwright/crates/plugwright-wasmer`.
- Almost every crate is at version 0.1.0. `file-backup` and `target-prune` are at 0.2.0,
  `shell-completions` at 0.1.1 and `sccache-r2` at 0.1.0-alpha.1.
- These crates have at least one `<crate>-v<version>` release tag in the repository:
  `abi-drift`, `change-preview`, `file-backup`, `fs-kit`, `gettext-catalog`, `keychain-secret`,
  `operation-icons`, `sccache-r2`, `shell-completions`, `sqlite-change-feed`,
  `telemetry-setup`.
- These crates say `publish = false` and are consumed by path or by git revision: `lockstep`,
  `owner-listener`, `rgba-png`, `workspace-graph`, `plugwright-wasmer` and the plugwright
  examples.
- [[lockstep]] has its ordered locks, its run-time detector and its lock-free types; model tests are not written yet.
- The default license is `GPL-3.0-or-later` (`[workspace.package]`). Several crates set their
  own: `MIT`, `MIT OR Apache-2.0`, `Apache-2.0`, `MIT AND MPL-2.0`, or
  `GPL-3.0-or-later OR LicenseRef-Royalty-Free`. Each module note states the license of its
  crate.

Planned work, as recorded in the plan files:

- [`roadmap.md`](../roadmap.md) lists approved crates that do not exist yet: `path-within`,
  `lock-file`, `dir-ops`, `daemon-core`, `local-endpoint` and `login-service`, and the consumer
  migrations that follow them.
- [`plan.md`](../plan.md) holds the open tasks, including a planned `build-dir-kit` crate and a
  `buildx-cli` tool (tasks T50 to T54). The background for those is
  [[/research|build directory research]].
- [`done.md`](../done.md) records finished tasks.

## Relation to other pyrlyn repositories

- `ci.yml` is generated from [`ci/cue`](../ci/cue) with the shared CUE module of `pyrlyn/ci`. The
  comment command and the release path call shared workflows from the same repository
  (`ci-command.yml`, `bump.yml`, `ci-rust.yml`, `notify-release-failure.yml`).
- `renovate.json` extends the organization configuration in `pyrlyn/.github`.
- Member `justfile`s can call `swarfr` to clean `target/` after tests; it is optional and the
  recipe is skipped when the tool is not installed.

No crate in this workspace depends on code from another pyrlyn repository: the dependency
direction is from the applications to these crates.

> [!note]
> The `repository` field of every `Cargo.toml`, the README badges and several documents name
> `https://github.com/pyrlyn/crates`. The GitHub repository is `pyrlyn/rust-crates`.

## Where to go next

- [[Build]]: toolchain, commands, CI and the release path.
- [[Usage]]: how to depend on a crate and how to run the command-line tools.
- [[Home]]: the map of every note.
