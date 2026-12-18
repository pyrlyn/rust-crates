---
title: text-sanitize
tags:
  - rust-crates
  - module
---

# text-sanitize

Makes untrusted text safe to print by removing terminal escape sequences, control characters, bidi overrides and invisible characters.

| | |
| --- | --- |
| Path | [`rust/text-sanitize`](../../rust/text-sanitize) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.86 |
| License | GPL-3.0-or-later OR LicenseRef-Royalty-Free |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `clean(text, &Options)`: the scanner; borrows its input when nothing was removed.
- Presets: `Options::TERMINAL` (`sanitize`, `sanitize_with`), `Options::PROSE` (`sanitize_prose`), `Options::RECORD` (`terminal_noise`).
- `Escapes`, `LineEnds`, `Invisibles`: the fields of `Options`.
- `skip_escape(bytes, at)`: find the end of an escape sequence in a byte stream that may not be valid UTF-8.

## Behavior and limits

- `\n` and `\t` always stay. The output of every preset is itself clean.
- The crate has no dependencies.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: none.

## Source and tests

- [`src/`](../../rust/text-sanitize/src): `lib.rs`.
- [`tests/`](../../rust/text-sanitize/tests): integration tests.
- Crate README: [`rust/text-sanitize/README.md`](../../rust/text-sanitize/README.md).
- Changelog: [`rust/text-sanitize/CHANGELOG.md`](../../rust/text-sanitize/CHANGELOG.md).

Back to [[Modules]].
