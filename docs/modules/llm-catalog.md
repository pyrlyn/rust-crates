---
title: llm-catalog
tags:
  - rust-crates
  - module
---

# llm-catalog

A model catalog for LLM agents: for a model id, its context window, max output, efforts, capability flags and price. Rows are merged from layers that each override the last by id.

| | |
| --- | --- |
| Path | [`rust/llm-catalog`](../../rust/llm-catalog) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Catalog::builtin()` and `Catalog::load(..)`: build the catalog; `get(id)`, `rows()`, `warnings()`, `overlay_served(..)`.
- `ModelRow`, `RowSource`, `PluginModel`, `PluginPrice`, `PluginModels`.
- `PriceTable`: `embedded()`, `parse(content)`, `price_for(model)`, `cost(usage, price)`, `apply(model, usage)`.
- `models_schema()`, `prices_schema()`: the JSON Schemas of the two data files.
- Re-exports `ProviderModel`, `Capabilities` and `effort_for` from [[llm-wire]].

## Behavior and limits

- Layer order: built-in rows (embedded `models.toml` and `prices.toml`), plugin rows (fill-only), the host's configured entries, then a user price file.
- The crate does no I/O beyond parsing an embedded or caller-supplied string. The JSON Schemas are kept in `schema/`.

## Dependencies

- Workspace crates it depends on: [[llm-wire]].
- Workspace crates that depend on it: none.
- Third-party crates: `figment`, `schemars`, `serde`, `serde_json`, `thiserror`.

## Source and tests

- [`src/`](../../rust/llm-catalog/src): `catalog.rs`, `config.rs`, `lib.rs`, `price.rs`.
- Crate README: [`rust/llm-catalog/README.md`](../../rust/llm-catalog/README.md).
- Changelog: [`rust/llm-catalog/CHANGELOG.md`](../../rust/llm-catalog/CHANGELOG.md).

Back to [[Modules]].
