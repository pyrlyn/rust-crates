---
title: rust-crates documentation
tags:
  - rust-crates
  - moc
---

# rust-crates

Small, focused Rust crates shared by other pyrlyn tools. This note is the map of the vault: the
repository root is the vault, and notes live in `docs/`.

## Start here

- [[Overview]]: what the repository is, who it is for, what exists today and what is planned.
- [[Architecture]]: how the crates group, which depend on each other, and the path from a
  commit to a release.
- [[Build]]: toolchain, commands, CI and the release path.
- [[Usage]]: depending on a crate and running the command-line tools.
- [[remaining-work|Remaining work]]: what is still open, by priority.

## Modules

[[Modules]] is the index with one line per crate.

Files and paths: [[app-home]], [[atomic-replace]], [[file-backup]], [[fs-kit]],
[[change-preview]].

Change-scoped checks: [[git-changed-paths]], [[path-gates]], [[cargo-changed-packages]],
[[scoped-check]], [[workspace-graph]], [[crates-test-support]].

Build and CI tooling: [[target-prune]], [[sccache-r2]], [[abi-drift]],
[[cargo-profile-check]].

Terminal output, text and images: [[operation-icons]], [[shell-completions]],
[[text-sanitize]], [[gettext-catalog]], [[d2-render]], [[rgba-png]].

Configuration, secrets, telemetry and storage: [[config-schema]], [[keychain-secret]],
[[telemetry-setup]], [[sqlite-change-feed]].

LLM agent stack: [[llm-wire]], [[llm-http]], [[llm-wire-anthropic]], [[llm-wire-openai]],
[[llm-catalog]], [[agent-loop]], [[agent-ext]], [[agent-host-config]], [[mcp-client-host]],
[[perm-rules]], [[shell-classify]], [[proc-sandbox]], [[speech-capture]], [[llm-testkit]].

Local services: [[owner-listener]].

Dependency injection: [[injecta]], [[injecta-macros]], [[injecta-swift]].

Plugins: [[plugwright]], [[wasm-plugin-host]].

Concurrency: [[lockstep]].

## Design, research and reference

- [[rust/plugwright/design|plugwright design]]: architecture, decisions and security model of
  plugwright.
- [[rust/plugwright/research|plugwright research]]: sources and rejected alternatives.
- [[rust/lockstep/docs/research|lockstep research]]: how lockstep is meant to prevent
  deadlocks, and what it reuses.
- [[/research|build directory research]]: keeping only the last builds in a Cargo `target/` directory.
- [[performance]]: what injecta costs at run time, with measurements.
- [[SONARCLOUD]]: SonarCloud setup for maintainers.

## Repository files

These stay plain Markdown and are read by tools or by GitHub:

- [README.md](../README.md): crate table, commands, release process, secrets, license.
- [AGENTS.md](../AGENTS.md): rules for working in the repository.
- [plan.md](../plan.md), [todo.md](../todo.md), [done.md](../done.md): tasks.
- [roadmap.md](../roadmap.md), [ideas.md](../ideas.md): approved and unapproved future work.
- [toolchain.md](../toolchain.md): tools and direct dependencies.
- Each crate's own `README.md`, `CHANGELOG.md` and plan files under `rust/<crate>/`.
