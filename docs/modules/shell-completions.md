---
title: shell-completions
tags:
  - rust-crates
  - module
---

# shell-completions

Shared clap shell completion generation. It wraps `clap_complete` and adds a generator for Clink, the completion system for `cmd.exe`.

| | |
| --- | --- |
| Path | [`rust/shell-completions`](../../rust/shell-completions) |
| Kind | library |
| Version | 0.1.1 |
| Edition | 2021 |
| Minimum Rust | 1.86 |
| License | MIT |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Shell`: `Bash`, `Zsh`, `Fish`, `Powershell`, `Elvish`, `Clink`.
- `generate(shell, command, writer)`: write the script for one of the six shells.
- `script(generator, command)`: return the bytes, for application-specific additions.
- `Clink`: the `clap_complete` generator for Clink.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `clap`, `clap_complete`.

## Source and tests

- [`src/`](../../rust/shell-completions/src): `lib.rs`.
- Crate README: [`rust/shell-completions/README.md`](../../rust/shell-completions/README.md).

Back to [[Modules]].
