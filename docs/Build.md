---
title: Build and test
tags:
  - rust-crates
  - guide
---

# Build and test

## Toolchain

| Tool | Version | Pinned in | Used for |
| --- | --- | --- | --- |
| Rust | 1.99.1, profile `minimal`, components `rustfmt`, `clippy`, `rust-src` | [`rust-toolchain.toml`](../rust-toolchain.toml) and [`mise.toml`](../mise.toml) | Everything. CI installs Rust from `mise.toml`. |
| sccache | 0.18.0 (Linux, macOS) | `mise.toml` | Optional compiler cache; `mise.toml` sets `RUSTC_WRAPPER` only where it is installed. |
| mold | 2.42.1 (Linux) | `mise.toml` | Optional linker; `mise.toml` sets the Linux target rustflags only where it is installed. |
| cargo-workspaces | 0.4.2 | `mise.toml` | `cargo ws` for selective publishing. |
| jactionlint | 2.0.2 | `mise.toml` | Lints workflows, composite actions and `dependabot.yml`. |
| hk | 2.5.0 | `mise.toml` | Runs jactionlint as a pre-push hook ([`hk.pkl`](../hk.pkl)). |
| shellcheck | 0.11.0 | `mise.toml` | Used by jactionlint for `run:` scripts. |

`rust-src` is installed so that rustc quotes the standard library's source in diagnostics and
trybuild's expected stderr is the same on every machine.

Each crate declares its own minimum Rust (`rust-version`); the module notes list them. The
workspace itself is always built with the pinned toolchain.

Other requirements, by crate:

- `git` on `PATH` for [[git-changed-paths]] and [[scoped-check]].
- The ALSA headers on Linux (`libasound2-dev`, `pkg-config`) for [[speech-capture]].
- The `wasm32-unknown-unknown` target for the plugwright tests, which build Wasm plugins
  (`rustup target add wasm32-unknown-unknown`).

Linkers: on Windows MSVC targets, [`.cargo/config.toml`](../.cargo/config.toml) selects
`rust-lld`. A Cranelift configuration for opt-in nightly dev builds is in
`.cargo/cranelift.toml`. The longer tool table is in [`toolchain.md`](../toolchain.md).

## Commands

From the workspace root:

```bash
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
```

A single crate:

```bash
cargo test -p file-backup --locked
```

Workflow lint and the pre-push hook:

```bash
mise x -- jactionlint                  # lint workflows, composite actions, dependabot.yml
mise x -- jactionlint --baseline-write # refresh the baseline after fixing findings
mise x -- hk install --mise            # install the pre-push hook once per clone
```

Most crates have a `justfile` whose `test` recipe runs `cargo test` and then an optional
`swarfr` cleanup of `target/`. Some have more recipes; `rust/injecta/justfile` has `check`,
`docs`, `bless-ui`, `bench` and `bench-criterion`.

### Feature-specific checks

The workspace test run builds default features only. CI runs these in addition, on Linux
x86_64:

```bash
cargo test -p telemetry-setup --features otlp --locked
cargo test -p llm-http --no-default-features --locked
cargo clippy -p llm-http --no-default-features --all-targets --locked -- -D warnings
cargo test -p llm-http --no-default-features --features test-util --locked
cargo build -p llm-wire --target wasm32-unknown-unknown --locked
cargo build -p llm-http --no-default-features --target wasm32-unknown-unknown --locked
cargo clippy -p plugwright-loader --no-default-features --all-targets --locked -- -D warnings
cargo clippy -p plugwright-sdk -p wasm-hello --target wasm32-unknown-unknown --locked -- -D warnings
cargo test -p plugwright-host --benches --locked
cargo test -p wasm-plugin-host -p plugwright-extism \
  --features wasm-plugin-host/pulley,plugwright-extism/pulley --locked
```

### plugwright tasks

[`rust/plugwright/mise.toml`](../rust/plugwright/mise.toml) defines tasks that run from
`rust/plugwright`:

| Task | Runs |
| --- | --- |
| `mise run check` | `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` |
| `mise run test` | `cargo test --workspace` |
| `mise run demo` | The host demo through `examples/plugwright.toml` |
| `mise run doctor` | `cargo plugwright doctor` on the demo manifest |
| `mise run install` | `cargo install --locked --path crates/cargo-plugwright` |
| `mise run test-wasmer` | `cargo test` in `crates/plugwright-wasmer` (separate lockfile) |
| `mise run perf` | `cargo bench -p plugwright-host --bench perf` |

### Swift package

`packages/swift/injecta` is built with SwiftPM from its own directory and is not covered by
the workflows in this repository. See [[injecta-swift]].

## What CI runs

| Workflow | When | What |
| --- | --- | --- |
| [`ci.yml`](../.github/workflows/ci.yml) | push to `main`, pull requests, manual | `commits`: every commit subject of a pull request must be a conventional commit. `rust`: the shared `pyrlyn/ci` `ci-rust.yml` (fmt, clippy, check, tests) on Linux x86_64, Linux aarch64, macOS aarch64 and Windows x86_64, then on Linux x86_64 the feature-specific checks above and `cargo publish --dry-run` for the release-ready crates. `jactionlint`: workflow lint and `python3 .github/scripts/test_release.py`. |
| [`pipeline.yml`](../.github/workflows/pipeline.yml) | push to `main`, pull requests, weekly, manual | The shared `pyrlyn/ci` `ci.yml`, configured by [`.github/infra.yml`](../.github/infra.yml): CodeQL for `actions` and `rust`, Semgrep and actionlint (named in the workflow's header comment), and SonarCloud with LCOV coverage from `cargo llvm-cov`. Snyk is off. |
| [`publish-crates.yml`](../.github/workflows/publish-crates.yml) | changes under `rust/`, `Cargo.toml`, `Cargo.lock`, `mise.toml` | Lists changed crates with `cargo ws changed` and runs `cargo ws publish --publish-as-is`; a dry run unless enabled (see below). |
| [`bump.yml`](../.github/workflows/bump.yml) | manual | Starts a release of one crate. |
| [`release.yml`](../.github/workflows/release.yml) | dispatched by `bump.yml` | Publishes the tagged crate. |

Draft pull requests skip the `commits` and `rust` jobs, the pipeline and the publish dry run
until they are marked ready for review.

The conventional-commit check accepts the types `feat`, `fix`, `docs`, `style`, `refactor`,
`perf`, `test`, `build`, `ci`, `chore` and `revert`, with an optional scope. release-plz
derives versions and changelogs from these subjects.

SonarCloud setup is described in [[SONARCLOUD]].

## Release

Any workspace crate without `publish = false` can be released, one crate per run, each with
its own version, `rust/<crate>/CHANGELOG.md` and `<crate>-v<version>` tag.

```bash
gh workflow run bump.yml -f package=<crate>
```

1. `bump.yml` checks with [`.github/scripts/release-crate.sh`](../.github/scripts/release-crate.sh)
   that the crate is a workspace member, is publishable, and that the workspace crates it
   depends on are already on crates.io.
2. The shared `pyrlyn/ci` bump workflow runs `release-plz update`
   ([`release-plz.toml`](../release-plz.toml)), opens a pull request with one
   `chore: release <crate>-vX.Y.Z` commit, and rebase-merges it once the required checks are
   green.
3. It tags the commit that landed on `main`, creates a draft GitHub release with the crate's
   changelog section, and dispatches `release.yml` on the tag.
4. `release.yml` runs the Rust gate again on the tagged commit, runs
   `cargo publish -p <crate> --locked`, and publishes the draft.

Inputs of `bump.yml`: `package` (required), `prerelease` (a semver suffix such as `alpha.1`,
handled by [`scripts/prerelease.sh`](../scripts/prerelease.sh)), `level`, `dry-run`, and
`release-untagged-head` (handled by [`scripts/release-current.sh`](../scripts/release-current.sh)).
Every GitHub release from this repository is marked as a prerelease with the title suffix
"(dev build)".

Secrets the release path needs: `CARGO_REGISTRY_TOKEN` and `RELEASE_PLZ_TOKEN`. The root
[`README.md`](../README.md) explains where they come from, the release order of the plugwright
crates and the crates.io rate limits.

> [!warning]
> `bump.yml` and the root README both record that the shared bump workflow runs a bare
> `release-plz update`, which can update other releasable crates in the same commit. They state
> it must select the one package before it is used to release from this multi-crate workspace.

### Selective publishing

`publish-crates.yml` uses cargo-workspaces. `cargo ws publish --publish-as-is` uploads, in
dependency order, only the crates whose `Cargo.toml` version is not on crates.io yet.

- On a pull request it is always a dry run (`--dry-run --no-verify`).
- On a push to `main` it is real only when the repository variable `CRATES_PUBLISH` is `true`.
- A manual run with `dry-run: false` publishes for real.

It creates no tags and no GitHub releases.
