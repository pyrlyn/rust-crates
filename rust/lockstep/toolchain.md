# Toolchain

| Program | How to install | Why here | Source |
| --- | --- | --- | --- |
| rustc | mise | Build | https://github.com/rust-lang/rust |

## cargo

| Package | Where | Source | Why here |
| --- | --- | --- | --- |
| loom | local, model tests only | https://crates.io/crates/loom | Runs the model tests in every interleaving |
| parking_lot | local, tests only | https://crates.io/crates/parking_lot | Locks that the clippy config must reject |
| sdd | local | https://crates.io/crates/sdd | Lock-free queue and stack behind `lockfree`, without `unsafe` here |
