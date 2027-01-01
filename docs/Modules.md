---
title: Modules
tags:
  - rust-crates
  - module
---

# Modules

Every crate directly under `rust/` has one note under `docs/modules/`. The plugwright
crates and their examples share the single note [[plugwright]]. The Swift
package under `packages/swift/injecta` is described in [[injecta-swift]].

The groups below are a reading aid, not a structure in the repository: all crates sit
side by side under `rust/`. How the groups relate is in [[Architecture]].

## Files and paths

| Crate | Version | Kind | Releasable | Purpose |
| --- | --- | --- | --- | --- |
| [[app-home]] | 0.1.0 | library | yes | Resolves where a command-line application keeps its files, with the same rules on every operating system: the user home, an application home (`$APP_HOME` or `~/.app`) and the XDG config, data, cache and state directories. |
| [[atomic-replace]] | 0.1.0 | library | yes | Replaces a file so that a reader sees either the old bytes or the new ones. |
| [[change-preview]] | 0.1.0 | library | yes | Renders what a command would change before it changes anything: a unified diff or `--stat` line per edited file, one line per removal with size and file count, and a totals line. |
| [[file-backup]] | 0.2.0 | library | yes | Copies a file to `<name>.bak-<unix-seconds>` before it is replaced. |
| [[fs-kit]] | 0.1.0 | library | yes | One entry point for file and directory work: path identity without the Windows `\\?\` prefix, atomic writes, tree usage, tree copy and removal, and sibling backups. |

## Change-scoped checks

| Crate | Version | Kind | Releasable | Purpose |
| --- | --- | --- | --- | --- |
| [[cargo-changed-packages]] | 0.1.0 | library | yes | Computes the workspace packages a set of changed paths affects, including reverse dependencies. |
| [[crates-test-support]] | 0.1.0 | library | no | Throwaway git repositories and cargo workspaces for the tests of the change-scoped check crates. |
| [[git-changed-paths]] | 0.1.0 | library | yes | Lists the paths a git working tree changed relative to a base ref: commits since the merge base, staged and unstaged edits, untracked files that are not ignored, deleted files and both sides of a rename. |
| [[path-gates]] | 0.1.0 | library | yes | Maps changed paths to named gates by glob rules from a TOML config. |
| [[scoped-check]] | 0.1.0 | binary | yes | Binary that runs only the check commands a change touches. |
| [[workspace-graph]] | 0.1.0 | library | no | Loads a Cargo workspace's direct dependency graph and asserts rules over it in tests, so the dependency direction of an architecture cannot drift from the `Cargo.toml` files. |

## Build and CI tooling

| Crate | Version | Kind | Releasable | Purpose |
| --- | --- | --- | --- | --- |
| [[abi-drift]] | 0.1.0 | library | yes | Drift tests for generated bindings. |
| [[cargo-profile-check]] | 0.1.0 | binary | yes | Checks that the `[profile.*]` sections of Cargo manifests match a shared template and prints one line per difference. |
| [[sccache-r2]] | 0.1.0-alpha.1 | library and binary | yes | Library and binary that wire sccache to a Cloudflare R2 bucket from environment variables. |
| [[target-prune]] | 0.2.0 | binary | yes | Binary that keeps a Cargo `target/` directory from growing: it keeps the artifacts of the last N build runs plus everything they transitively depend on and deletes the rest. |

## Terminal output, text and images

| Crate | Version | Kind | Releasable | Purpose |
| --- | --- | --- | --- | --- |
| [[d2-render]] | 0.1.0 | library | yes | Renders D2 diagrams from Rust. |
| [[gettext-catalog]] | 0.1.0 | library | yes | gettext `.po` catalogs for an application's own strings in pure Rust: plural rules, named placeholders, language negotiation and per-message fallback. |
| [[operation-icons]] | 0.1.0 | library | yes | Emoji icons for the verb of a status line, and the fixed-width gutter that keeps lines with and without an icon aligned. |
| [[rgba-png]] | 0.1.0 | library | no | RGBA8 frames and PNG files: encode, decode any PNG to RGBA under an allocation cap, compare pixels with a threshold and build diff images. |
| [[shell-completions]] | 0.1.1 | library | yes | Shared clap shell completion generation. |
| [[text-sanitize]] | 0.1.0 | library | yes | Makes untrusted text safe to print by removing terminal escape sequences, control characters, bidi overrides and invisible characters. |

## Configuration, secrets, telemetry and storage

| Crate | Version | Kind | Releasable | Purpose |
| --- | --- | --- | --- | --- |
| [[config-schema]] | 0.1.0 | library | yes | Schema-checked TOML configuration helpers, generic over the caller's config type: a stale-JSON-Schema check, layered loading with per-key provenance, and comment-preserving key edits. |
| [[keychain-secret]] | 0.1.0 | library | yes | Application secrets from an environment variable or the OS keychain, never from a config file. |
| [[sqlite-change-feed]] | 0.1.0 | library | yes | Change feed for a SQLite database shared between processes. |
| [[telemetry-setup]] | 0.1.0 | library | yes | `tracing` setup for an application: a rotating JSON log file, an optional human log on stderr and, behind the `otlp` feature, OTLP/HTTP trace export. |

## LLM agent stack

| Crate | Version | Kind | Releasable | Purpose |
| --- | --- | --- | --- | --- |
| [[agent-ext]] | 0.1.0 | library | yes | Extension points an agent host loads from files a user or a repository wrote: `SKILL.md` skills and Claude-Code-style shell hooks. |
| [[agent-host-config]] | 0.1.0 | library | yes | Registers and unregisters an MCP server in an agent host's JSON config file, changing only the caller's entry. |
| [[agent-loop]] | 0.1.0 | library | yes | A neutral LLM agent turn loop: submissions go in, events come out. |
| [[llm-catalog]] | 0.1.0 | library | yes | A model catalog for LLM agents: for a model id, its context window, max output, efforts, capability flags and price. |
| [[llm-http]] | 0.1.0 | library | yes | HTTP plumbing for LLM provider wires: credential lookup, auth headers, error mapping, retry with backoff and Server-Sent-Events framing. |
| [[llm-testkit]] | 0.1.0 | library | yes | Re-exports the cassette of [[llm-http]]: record and replay HTTP bodies in tests with secrets masked. |
| [[llm-wire]] | 0.1.0 | library | yes | The provider contract an agent loop depends on instead of any model backend: the `Provider` trait, the neutral request it takes and the event stream it returns. |
| [[llm-wire-anthropic]] | 0.1.0 | library | yes | The Anthropic Messages wire over [[llm-wire]] and [[llm-http]]: request translation, the SSE stream parser and a streaming client. |
| [[llm-wire-openai]] | 0.1.0 | library | yes | The OpenAI wires over [[llm-wire]] and [[llm-http]]: Chat Completions, also used for OpenAI-compatible endpoints, and the Responses API. |
| [[mcp-client-host]] | 0.1.0 | library | yes | The client half of an MCP host over `rmcp`: discovery of declared servers, a fail-open `connect_all`, OAuth with an injectable token store, elicitation mapping and deferred, namespaced tools. |
| [[perm-rules]] | 0.1.0 | library | yes | Decides whether a tool call runs, asks or is refused, from rules a user wrote. |
| [[proc-sandbox]] | 0.1.0 | library | yes | Confines a child process and the paths handed to it: Seatbelt on macOS, bubblewrap or Landlock plus seccomp on Linux, and a path guard for workspace roots. |
| [[shell-classify]] | 0.1.0 | library | yes | Rates a bash command line before anything runs it, using tree-sitter-bash. |
| [[speech-capture]] | 0.1.0 | library | yes | Everything between a sound source and a speech-to-text engine: microphone capture, audio file decode, resampling to 16 kHz mono and an energy voice-activity detector, with optional whisper.cpp transcription. |

## Local services

| Crate | Version | Kind | Releasable | Purpose |
| --- | --- | --- | --- | --- |
| [[owner-listener]] | 0.1.0 | library | no | Owner-only local RPC transport for a per-user agent: a Unix socket or a Windows named pipe that only the owning user can reach, with peer information exposed through tonic's `Connected` trait, plus login-service install. |

## Dependency injection

| Crate | Version | Kind | Releasable | Purpose |
| --- | --- | --- | --- | --- |
| [[injecta]] | 0.1.0 | library | yes | Compile-time dependency injection: one `container!` declaration, `#[derive(Injectable)]` on the types, and `resolve`. |
| [[injecta-macros]] | 0.1.0 | procedural macro library | yes | The procedural macros behind [[injecta]]: `container!`, `#[derive(Injectable)]` and `#[injectable]`. |
| [[injecta-swift]] | not versioned | Swift package | no | Swift counterpart of injecta. |

## Plugins

| Crate | Version | Kind | Releasable | Purpose |
| --- | --- | --- | --- | --- |
| [[wasm-plugin-host]] | 0.1.0 | library | yes | Runs WebAssembly plugins with extism: one worker thread per plugin, a memory cap, per-call deadlines and a control lane served before events. |
| [[plugwright]] | 0.1.0 | library family, `cargo plugwright`, runner | yes, except `plugwright-wasmer` and the examples | Plugin manager for Rust hosts: builds, caches, loads, isolates and unloads native and Wasm plugins. |

## Concurrency

| Crate | Version | Kind | Releasable | Purpose |
| --- | --- | --- | --- | --- |
| [[lockstep]] | 0.1.0 | library | no | Locks that cannot deadlock, by one global acquisition order or lock-free structures. |

"Releasable" means the crate's `Cargo.toml` does not say `publish = false`, so the
release workflow accepts it; see [[Build#Release]].
