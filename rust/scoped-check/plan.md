# scoped-check

Run only the check commands a change touches.

## Cloud review findings (2026-10-08)

New bugs, dead code and moves for `scoped-check` from a read-only Cursor cloud review of crates-packages `main` at `eaf543e` (agent `bc-e41445c4-afae-5c7d-a3c3-d96640037ad5`; full report: `cloud/crates.md` in the private `listepo/roadmap` repo). They take ids T2–T7, ordered P0, P1, P2; T2–T5 are done (root `done.md` T5–T9). **confirmed** means seen in the tree or reproduced; **suspected** means plausible from the code but not proven (nothing was run on Windows or macOS). Line numbers are as of the review. T5–T7 cover the whole repository, which has no root plan; they are filed here because scoped-check composes the other crates. None of these is in the task table yet: to take one, add its row the usual way.

| ID | Priority | Kind | Status | Where | Fix |
| --- | --- | --- | --- | --- | --- |
| T6 | P2 | dead code | confirmed | `sonar-project.properties:6`; `README.md` badge | Sonar indexes only `change-preview/src` and `file-backup/src`, so four crates get no analysis, and the README badge still says `listepo_crates-packages`. List every crate's `src/` and fix the badge. |
| T7 | P2 | dead code | confirmed | `.coderabbit.yaml:4` | It names `.github/workflows/coderabbit-issues.yml`, which is not in the tree. Drop the reference or add the workflow. |

Not added: the open PRs #26 (`atomic-replace`), #29 (`app-home`) and #30 (`injecta`) bring crates into this repo; the review only confirmed that the PRs exist.

| # | Status | Priority | Complexity | Readiness | Agent |
| --- | --- | --- | --- | --- | --- |
