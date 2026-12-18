---
title: telemetry-setup
tags:
  - rust-crates
  - module
---

# telemetry-setup

`tracing` setup for an application: a rotating JSON log file, an optional human log on stderr and, behind the `otlp` feature, OTLP/HTTP trace export. Secrets are masked before any line or span leaves the process.

| | |
| --- | --- |
| Path | [`rust/telemetry-setup`](../../rust/telemetry-setup) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | MIT OR Apache-2.0 |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `Settings::new(..)` with `filter_from_env(var)`; fields include `extra_secret_patterns`. `DEFAULT_MAX_FILES` is 14.
- `init(&settings)`: install the subscriber and return a `Guard`; keep it alive until the end of `main`.
- `subscriber(&settings)`: build the same subscriber without installing it.
- `redact`: `Redactor`, `scrub_text`, `scrub_json`, `scrub_line`, `is_secret_name`, `REDACTED`.
- `Scrubbed`, `ScrubWriter`: the masking writer for applications that build their own layers.

## Features

| Feature | Default | Enables |
| --- | --- | --- |
| `otlp` | no | `dep:opentelemetry`, `dep:opentelemetry-otlp`, `dep:opentelemetry_sdk`, `dep:tracing-opentelemetry` |

## Behavior and limits

- CI runs `cargo test -p telemetry-setup --features otlp` in addition to the workspace run, because the workspace run builds default features only.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `opentelemetry`, `opentelemetry-otlp`, `opentelemetry_sdk`, `regex`, `serde_json`, `thiserror`, `tracing`, `tracing-appender`, `tracing-opentelemetry`, `tracing-subscriber`.

## Source and tests

- [`src/`](../../rust/telemetry-setup/src): `lib.rs`, `otlp.rs`, `redact.rs`, `writer.rs`.
- [`tests/`](../../rust/telemetry-setup/tests): integration tests.
- Crate README: [`rust/telemetry-setup/README.md`](../../rust/telemetry-setup/README.md).
- Changelog: [`rust/telemetry-setup/CHANGELOG.md`](../../rust/telemetry-setup/CHANGELOG.md).

Back to [[Modules]].
