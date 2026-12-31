---
title: Build and test
tags:
  - rust-crates
  - guide
---

# Build and test

## Toolchain

[`mise.toml`](../mise.toml) pins every tool; read the versions there. Rust is pinned a second time in
[`rust-toolchain.toml`](../rust-toolchain.toml) for `rustup`, and CI fails when the two differ.

| Tool | Used for |
| --- | --- |
| Rust, profile `minimal`, components `rustfmt`, `clippy`, `rust-src` | Everything. CI installs Rust from `mise.toml`. |
| sccache (Linux, macOS) | Optional compiler cache; `mise.toml` sets `RUSTC_WRAPPER` only where it is installed. |
| mold (Linux) | Optional linker; `mise.toml` sets the Linux target rustflags only where it is installed. |
| cargo-workspaces | `cargo ws` for selective publishing. |
| cue | Generates `ci.yml` and `ci-command.yml` from [`ci/cue`](../ci/cue). |
| arbitre | Lints workflows, composite actions and `dependabot.yml`. |
| hk | Runs arbitre as a pre-push hook ([`hk.pkl`](../hk.pkl)). |
| shellcheck | Used by arbitre for `run:` scripts. |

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
mise x -- arbitre                  # lint workflows, composite actions, dependabot.yml
mise x -- arbitre --baseline-write # refresh the baseline after fixing findings
mise x -- hk install --mise            # install the pre-push hook once per clone
```

Most crates have a `justfile` whose `test` recipe runs `cargo test` and then an optional
`swarfr` cleanup of `target/`. Some have more recipes; `rust/injecta/justfile` has `check`,
`docs`, `bless-ui`, `bench` and `bench-criterion`.

### Feature-specific checks

The workspace test run builds default features only. On Linux x86_64 CI also runs `llm-http`
without default features, the `otlp` feature of `telemetry-setup`, the Pulley features of the
extism hosts, the Wasm builds of `llm-wire`, `llm-http` and the plugwright guest crates, and
`cargo publish --dry-run` for the release-ready crates. The exact commands are in the `test` step
of the `rust` job in [`ci.yml`](../.github/workflows/ci.yml). Examples:

```bash
cargo test -p telemetry-setup --features otlp --locked
cargo test -p llm-http --no-default-features --locked
cargo build -p llm-wire --target wasm32-unknown-unknown --locked
cargo clippy -p plugwright-sdk -p wasm-hello --target wasm32-unknown-unknown --locked -- -D warnings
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
| [`ci.yml`](../.github/workflows/ci.yml) | a pull request once, when it is opened or marked ready for review; push to `main`, weekly, manual | The checks below. |
| [`ci-command.yml`](../.github/workflows/ci-command.yml) | the comment `/ci` or `run ci` on a pull request | Starts `ci.yml` for the pull request's last commit. Later pushes start nothing by themselves. |
| [`publish-crates.yml`](../.github/workflows/publish-crates.yml) | changes under `rust/`, `Cargo.toml`, `Cargo.lock`, `mise.toml` | Lists changed crates with `cargo ws changed` and runs `cargo ws publish --publish-as-is`; a dry run unless enabled (see below). |
| [`bump.yml`](../.github/workflows/bump.yml) | manual | Starts a release of one crate. |
| [`release.yml`](../.github/workflows/release.yml) | dispatched by `bump.yml` | Publishes the tagged crate. |

All of them are generated: edit [`ci/cue`](../ci/cue) and run `mise run ci:gen`. `mise run
ci:check` fails when the committed files differ.

The jobs of `ci.yml`, in the order they start (a failed job stops the rest):

1. Checks: `commits` (every commit subject of a pull request must be a conventional commit),
   `rust / plan` (the two Rust pins agree), `rust / fmt`, `rust / clippy`, `arbitre` (also
   runs `python3 .github/scripts/test_release.py`), `cue` (`mise run ci:check`), `codeql`
   (`actions` and `rust`) and `semgrep`.
2. The `rust` job: check and tests on Linux x86_64 and aarch64, with the feature-specific checks
   above on x86_64.
3. The `rust-desktop` job: the same on macOS aarch64 and Windows x86_64.
4. `pipeline / gate`: fails unless every job above succeeded.

Draft pull requests skip all jobs, and the publish dry run, until they are marked ready for
review.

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
2. [`.github/scripts/bump.sh`](../.github/scripts/bump.sh) runs `release-plz update -p <crate>`
   ([`release-plz.toml`](../release-plz.toml)) and stops if the version or the changelog of another
   crate changed. It opens a pull request with one `chore: release <crate>-vX.Y.Z` commit, and
   rebase-merges it once `ci.yml` is green on it. A crate that depends on the released one gets
   the new version requirement in the same commit, and no new version.
3. It tags the commit that landed on `main`, creates a draft GitHub release with the crate's
   changelog section, and dispatches `release.yml` on the tag.
4. `release.yml` runs fmt, clippy and the tests again on the tagged commit (Linux), runs
   `cargo publish -p <crate> --locked`, and publishes the draft.

Inputs of `bump.yml`: `package` (required), `prerelease` (a semver suffix such as `alpha.1`,
handled by [`scripts/prerelease.sh`](../scripts/prerelease.sh)), `level`, `dry-run`, and
`release-untagged-head` (handled by [`scripts/release-current.sh`](../scripts/release-current.sh)).
Every GitHub release from this repository is marked as a prerelease with the title suffix
"(dev build)".

Secrets the release path needs: `CARGO_REGISTRY_TOKEN` and `RELEASE_PLZ_TOKEN`. The root
[`README.md`](../README.md) explains where they come from, the release order of the plugwright
crates and the crates.io rate limits.

A failed run of either workflow opens an issue labelled `release-failure`, or comments on the open
one about the same crate or tag. Two failures have a known way out:

- `bump.yml` cannot create the tag (HTTP 403, "Resource not accessible by integration"). The
  default token may not tag a commit that changes `.github/workflows`. bump tries
  `RELEASE_PLZ_TOKEN` next, which can if it has the workflows permission. Otherwise merge any other
  change and run again with `release-untagged-head`.
- `release.yml` failed after the tag exists. Fix the cause and run `release.yml` again on the tag;
  `bump.yml` refuses a version that is already tagged.

Nothing in the release path calls a workflow of another repository. The tests of its scripts are
[`test_release.py`](../.github/scripts/test_release.py), with a local git remote and stand-ins for
`gh`, `cargo` and `release-plz`.

### Selective publishing

`publish-crates.yml` uses cargo-workspaces. `cargo ws publish --publish-as-is` uploads, in
dependency order, only the crates whose `Cargo.toml` version is not on crates.io yet.

- On a pull request it is always a dry run (`--dry-run --no-verify`).
- On a push to `main` it is real only when the repository variable `CRATES_PUBLISH` is `true`.
- A manual run with `dry-run: false` publishes for real.

It creates no tags and no GitHub releases.
