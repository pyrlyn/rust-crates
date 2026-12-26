---
title: config-schema
tags:
  - rust-crates
  - module
---

# config-schema

Schema-checked TOML configuration helpers, generic over the caller's config type: a stale-JSON-Schema check, layered loading with per-key provenance, and comment-preserving key edits.

| | |
| --- | --- |
| Path | [`rust/config-schema`](../../rust/config-schema) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.86 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `schema`: `schema_text::<T>()` and `check_schema::<T>()`, which fails when the committed schema no longer matches the types and names the variable that regenerates it.
- `layers`: `Layers` with `defaults`, `toml_text`, `file`, `env`, `overrides`, `provider`, then `extract`, `load` (returns `Loaded<T>` with `Provenance`), `leaves`, `origin_of`; also `find_up` and `git_root`.
- `env`: `EnvLayer`, which matches `PREFIX_*` variables against the key tree of the defaults.
- `edit`: `plan_edit::<T>`, `plan_edit_foreign`, `read_entry`, `parse_value`, `value_from_json`, and `Edit::apply` (atomic write).

## Behavior and limits

- The crate doc states it is the one place that imports `figment`, `toml_edit` and `schemars` for config work.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `figment`, `schemars`, `serde`, `serde_json`, `thiserror`, `toml_edit`.

## Source and tests

- [`src/`](../../rust/config-schema/src): `edit.rs`, `env.rs`, `error.rs`, `layers.rs`, `lib.rs`, `reveal.rs`, `schema.rs`.
- Crate README: [`rust/config-schema/README.md`](../../rust/config-schema/README.md).
- Changelog: [`rust/config-schema/CHANGELOG.md`](../../rust/config-schema/CHANGELOG.md).

Back to [[Modules]].
