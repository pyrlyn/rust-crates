---
title: app-home
tags:
  - rust-crates
  - module
---

# app-home

Resolves where a command-line application keeps its files, with the same rules on every operating system: the user home, an application home (`$APP_HOME` or `~/.app`) and the XDG config, data, cache and state directories.

| | |
| --- | --- |
| Path | [`rust/app-home`](../../rust/app-home) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2021 |
| Minimum Rust | 1.86 |
| License | GPL-3.0-or-later (workspace default) |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `user_home()`: `HOME`, else `USERPROFILE`, else the OS account's home; an empty variable counts as unset.
- `app_home(var, dot_name)`: `$var` with a leading `~` expanded, else `<home>/<dot_name>`.
- `config_home()`, `data_home()`, `cache_home()`, `state_home()`: the XDG variable when it is an absolute path, else `~/.config`, `~/.local/share`, `~/.cache`, `~/.local/state`.
- `expand_tilde(path, home)`: expands `~`, `~/x` and `~\x`.
- `Dirs::from_env()` and `Dirs::with(lookup)`: the same resolvers over the process environment or an injected variable lookup, so tests do not touch the environment.

## Behavior and limits

- The crate has no dependencies.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: none.

## Source and tests

- [`src/`](../../rust/app-home/src): `lib.rs`.
- Crate README: [`rust/app-home/README.md`](../../rust/app-home/README.md).

Back to [[Modules]].
