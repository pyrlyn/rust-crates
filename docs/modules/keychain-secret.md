---
title: keychain-secret
tags:
  - rust-crates
  - module
---

# keychain-secret

Application secrets from an environment variable or the OS keychain, never from a config file. It also provides an in-memory store for tests and a guard against tests reaching the real keychain.

| | |
| --- | --- |
| Path | [`rust/keychain-secret`](../../rust/keychain-secret) |
| Kind | library |
| Version | 0.1.0 |
| Edition | 2024 |
| Minimum Rust | 1.98 |
| License | MIT OR Apache-2.0 |
| Publishing | releasable (no `publish = false`) |

## Entry points

- `resolve(env_var, account, store)` and `resolve_with(.., lookup)`: the variable when set and not blank, else the store; `None` when neither has a value. Returns `Resolved` with the `Secret` and its `Source`.
- `Secret`: redacted `Debug`, no `Display`, `reveal()` and `redacted()`.
- `SecretStore` trait with `Keychain`, `MemoryStore` and `NoStore`; `os_store(service, switch_var)` returns `NoStore` when the switch variable turns the keychain off.
- `reject_inline_secrets(toml_text, origin)` and `is_secret_key(name)`: refuse a config that holds a secret-named key.
- `guard::violations(root, forbidden)` with `guard::KEYCHAIN_CALLS`: for one test that fails when test code calls the real keychain.

## Behavior and limits

- `Keychain` uses the `keyring` crate: Keychain on macOS, Credential Manager on Windows, the Secret Service on Linux.

## Dependencies

- Workspace crates it depends on: none.
- Workspace crates that depend on it: none.
- Third-party crates: `keyring`, `thiserror`, `toml`.

## Source and tests

- [`src/`](../../rust/keychain-secret/src): `guard.rs`, `inline.rs`, `lib.rs`, `store.rs`.
- Crate README: [`rust/keychain-secret/README.md`](../../rust/keychain-secret/README.md).
- Changelog: [`rust/keychain-secret/CHANGELOG.md`](../../rust/keychain-secret/CHANGELOG.md).

Back to [[Modules]].
