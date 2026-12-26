---
title: gettext-catalog
tags:
  - rust-crates
  - module
---

# gettext-catalog

gettext `.po` catalogs for an application's own strings in pure Rust: plural rules, named placeholders, language negotiation and per-message fallback.

| | |
| --- | --- |
| Path | [`rust/gettext-catalog`](../../rust/gettext-catalog) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | MIT OR Apache-2.0 |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Localizer::new`, `Localizer::for_tags`, `Localizer::from_env`: build a localizer over the static `Locale` list the application ships.
- `Localizer::format(id, args)` and `try_format`: turn a message id into text; `with_constant` adds a value every message may use; `chain()` shows the fallback order.
- `Args`, `Value`: named arguments.
- `negotiate`, `parse_tag`, `requested_languages`: language selection from `LC_ALL`, `LC_MESSAGES`, `LANG` and the OS.
- Modules `catalog` (`Catalog::parse`, `Entry`), `format` (`pieces`, `placeholders`, `render`, `validate`) and `plural` (`PluralRule`).

## Behavior and limits

- A message that a translation lacks, leaves empty or marks fuzzy resolves from the next locale, then the default locale, then the source text. An unknown id renders as itself.
- Catalogs are parsed with `polib`; there is no libintl dependency.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `polib`, `sys-locale`, `thiserror`, `unic-langid`.

## Source and tests

- [`src/`](../../rust/gettext-catalog/src): `catalog.rs`, `format.rs`, `lib.rs`, `plural.rs`.
- [`tests/`](../../rust/gettext-catalog/tests): integration tests.
- Crate README: [`rust/gettext-catalog/README.md`](../../rust/gettext-catalog/README.md).
- Changelog: [`rust/gettext-catalog/CHANGELOG.md`](../../rust/gettext-catalog/CHANGELOG.md).

Back to [[Modules]].
