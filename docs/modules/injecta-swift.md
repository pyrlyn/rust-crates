---
title: Injecta (Swift)
aliases:
  - injecta-swift
tags:
  - rust-crates
  - module
---

# Injecta (Swift)

Compile-time dependency injection for Swift 6, the Swift counterpart of the Rust crate
[[injecta]]. A container is declared with `@Container`, the types it builds are marked
`@Injectable`, and macros write the wiring as ordinary initializer calls. A build-tool plugin
checks the whole graph across files and reports a missing entry, a dependency cycle or a scope
violation at compile time.

It is a Swift package, not a member of the Cargo workspace, and the Rust CI does not build it.
Its README describes it as experimental and local, with no remote of its own.

| | |
| --- | --- |
| Path | [`packages/swift/injecta`](../../packages/swift/injecta) |
| Kind | Swift package (`Package.swift`, swift-tools-version 6.2) |
| Platforms | macOS 15, iOS 18, tvOS 18, watchOS 11, visionOS 2 |
| Dependency | `swift-syntax` from 604.0.0 |

## Products and targets

| Name | Kind | Role |
| --- | --- | --- |
| `Injecta` | library | The runtime and the macro declarations. |
| `InjectaGraph` | library | The graph model and its checks (missing, cycle, captive). No dependencies. |
| `InjectaSyntax` | target | Reads declarations from SwiftSyntax; shared by the macros and the checker. |
| `InjectaMacros` | macro | The `@Container`, `@Injectable` and entry macros. |
| `injecta-check` | executable | Checks the graph of every file of a target. |
| `InjectaCheckPlugin` | build-tool plugin | Runs `injecta-check` during the build. |

## Entry points

- `@Injectable` on each concrete type the container builds.
- `@Container final class` per lifetime, with entries `@Singleton var`, `@Transient var`,
  `@Provides(...) func`, `@Forward var` and plain `let` inputs.
- Entries are read as properties (`graph.repo`); tests pass `Overrides` to `init`.
- `InjectaCheckPlugin` is attached to the target that declares the container.

## Source and docs

- [`README.md`](../../packages/swift/injecta/README.md) and
  [`GUIDE.md`](../../packages/swift/injecta/GUIDE.md), the full guide. `llms.txt` and
  `llms-full.txt` are generated from the guide and `AGENTS.md`, so those files stay plain
  Markdown.
- [`Sources/`](../../packages/swift/injecta/Sources),
  [`Tests/`](../../packages/swift/injecta/Tests),
  [`Benchmarks/`](../../packages/swift/injecta/Benchmarks).

Back to [[Modules]].
