# crates-test-support

Throwaway git repositories and cargo workspaces for the tests of
[`git-changed-paths`](../git-changed-paths), [`cargo-changed-packages`](../cargo-changed-packages)
and [`scoped-check`](../scoped-check). Not published; use it as a dev-dependency by path, without a
version, so that `cargo publish` drops it:

```toml
[dev-dependencies]
crates-test-support = { path = "../crates-test-support" }
```

- `write`, `git`, `init_repo`, `commit_all`: files and commits, with the host's git config kept out.
- `workspace`, `manifest`, `generate_lockfile`: a cargo workspace where `a` depends on `b` and `c`
  is unrelated.
