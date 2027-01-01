// GitHub Actions CI of rust-crates. .github/workflows/*.yml are generated from this package with
// `mise run ci:gen`; `mise run ci:check` fails when they differ from the committed files. Edit the
// CUE, never the YAML. The rules every repository shares come from github.com/pyrlyn/ci/pipeline.
//
// Order: the linters and other checks, then the Linux tests, then macOS and Windows. A failed job
// stops the rest. A pull request starts CI once, when it is opened or marked ready for review;
// drafts and later pushes start nothing. Comment `/ci` or `run ci` on the pull request to run it for
// the last commit. GitHub does not count such a run on the pull request, so `manual-result` copies
// its result to the commit, the required checks included.
//
// One workflow carries every check the protect-main ruleset requires (`commits`, `rust / plan`,
// `rust / fmt`, `rust / <target>` and `pipeline / gate`), so the ruleset keeps its names.
package ci

import (
	"github.com/pyrlyn/ci/pipeline"
	shared "github.com/pyrlyn/ci/steps"
)

_semgrepImage: "semgrep/semgrep@sha256:acaac22ffc7b7cc5926de0751b223bce0b2491c33d18422fa72f632c78d81198"

// SKIP_CI_TESTS=true skips only the steps that run tests (a notice says so).
_testsSkipped: "vars.SKIP_CI_TESTS == 'true' || env.SKIP_CI_TESTS == 'true'"
_testsRun:     "vars.SKIP_CI_TESTS != 'true' && env.SKIP_CI_TESTS != 'true'"

// Fails the step unless rustc is the Rust that `rust / plan` read from mise.toml: every job
// fails on another rustc (trybuild's expected stderr depends on it).
_pinnedRust: {
	name: "Check the pinned Rust"
	env: RUST_VERSION: "${{ needs.plan.outputs.rust }}"
	run: """
		rustc --version
		rustc --version | grep -q "^rustc $RUST_VERSION " \\
		  || { echo "rustc is not the pinned Rust $RUST_VERSION" >&2; exit 1; }
		"""
}

// What a job that compiles the workspace does first. It needs `plan` and the TARGET variable.
_rustSetup: [
	shared.#Checkout & {with: "persist-credentials": false},
	// mise.toml's [env] makes sccache the rustc wrapper where mise installed it; sccache
	// has no Windows build in mise.toml, so Windows compiles without it.
	shared.#MiseInstall & {with: install_args: "rust ${{ runner.os != 'Windows' && 'sccache' || '' }}"},
	_pinnedRust,
	{
		uses: shared.#Actions.rustCache.ref
		with: {
			key:       "${{ env.TARGET }}"
			"save-if": "${{ github.ref == 'refs/heads/main' }}"
		}
	},
	{
		// The shared Cloudflare R2 bucket backs sccache when the secrets are there. Pull
		// requests and manual runs of a branch only read it. Without the secrets (fork pull requests, Dependabot) the
		// wrapper is turned off and the build runs uncached. The secrets reach later steps
		// through GITHUB_ENV because the sccache server cargo starts reads its environment.
		name: "sccache (R2)"
		if:   "runner.os != 'Windows'"
		env: {
			R2_ACCESS_KEY_ID:     "${{ secrets.R2_ACCESS_KEY_ID }}"
			R2_SECRET_ACCESS_KEY: "${{ secrets.R2_SECRET_ACCESS_KEY }}"
			SCCACHE_BUCKET:       "${{ vars.SCCACHE_BUCKET }}"
			SCCACHE_ENDPOINT:     "${{ vars.SCCACHE_ENDPOINT }}"
			SCCACHE_S3_RW_MODE:   "${{ github.ref != 'refs/heads/main' && 'READ_ONLY' || 'READ_WRITE' }}"
		}
		run: """
			if [ -z "$R2_ACCESS_KEY_ID" ] || [ -z "$R2_SECRET_ACCESS_KEY" ] || [ -z "$SCCACHE_BUCKET" ] || [ -z "$SCCACHE_ENDPOINT" ]; then
			  echo "RUSTC_WRAPPER=" >> "$GITHUB_ENV"
			  echo "::notice title=sccache::no R2 credentials, building without sccache"
			  exit 0
			fi
			# A cache that cannot start (a missing bucket, bad credentials) must not fail the
			# build: start the server once here and fall back to no wrapper if it fails.
			export SCCACHE_REGION=auto AWS_ACCESS_KEY_ID="$R2_ACCESS_KEY_ID" AWS_SECRET_ACCESS_KEY="$R2_SECRET_ACCESS_KEY"
			if ! sccache --start-server; then
			  echo "RUSTC_WRAPPER=" >> "$GITHUB_ENV"
			  echo "::warning title=sccache::the R2 cache did not start, building without sccache"
			  exit 0
			fi
			{
			  # sccache cannot cache incremental builds.
			  echo "CARGO_INCREMENTAL=0"
			  echo "SCCACHE_BUCKET=$SCCACHE_BUCKET"
			  echo "SCCACHE_ENDPOINT=$SCCACHE_ENDPOINT"
			  echo "SCCACHE_REGION=auto"
			  echo "SCCACHE_S3_RW_MODE=$SCCACHE_S3_RW_MODE"
			  echo "AWS_ACCESS_KEY_ID=$R2_ACCESS_KEY_ID"
			  echo "AWS_SECRET_ACCESS_KEY=$R2_SECRET_ACCESS_KEY"
			} >> "$GITHUB_ENV"
			"""
	},
	{
		// speech-capture links ALSA through cpal's alsa-sys on Linux. plugwright's tests
		// build Wasm plugins on every target, and mise's Rust does not bring that target.
		name: "Setup"
		run: """
			if [ "$RUNNER_OS" = Linux ]; then
			  sudo apt-get update
			  sudo apt-get install -y --no-install-recommends libasound2-dev pkg-config
			fi
			rustup target add wasm32-unknown-unknown
			"""
	},
]

// Publish dry-runs cover release-ready crates; feature-specific tests run on Linux x86_64 only.
_testCommand: """
	cargo test --workspace --locked
	if [ "$TARGET" = x86_64-unknown-linux-gnu ]; then
	  cargo publish --dry-run -p file-backup --locked
	  cargo publish --dry-run -p change-preview --locked
	  cargo publish --dry-run -p operation-icons --locked
	  cargo publish --dry-run -p fs-kit --locked
	  cargo publish --dry-run -p wasm-plugin-host --locked
	  cargo publish --dry-run -p telemetry-setup --locked
	  # The workspace run builds default features only; OTLP export is opt-in.
	  cargo test -p telemetry-setup --features otlp --locked
	  # Model tests: with `--cfg loom` lockstep uses the locks of loom, so they need their own build.
	  RUSTFLAGS="--cfg loom" cargo test -p lockstep --test loom --target-dir target/loom --locked
	  cargo publish --dry-run -p gettext-catalog --locked
	  cargo publish --dry-run -p text-sanitize --locked
	  cargo publish --dry-run -p llm-testkit --locked
	  cargo publish --dry-run -p sqlitex-vector --locked
	  # Off by default: SIMD kernels (the crate's other `unsafe` module) and rayon inserts.
	  cargo test -p sqlitex-vector --features simd,parallel --locked
	  cargo publish --dry-run -p sqlite-change-feed --locked
	  cargo publish --dry-run -p sqlitex-graph --locked
	  # The loadable extension (cdylib, host-owned SQLite) and the rtok importer are opt-in.
	  cargo clippy -p sqlitex-graph --no-default-features --features loadable --all-targets --locked -- -D warnings
	  cargo build -p sqlitex-graph --no-default-features --features loadable --lib --locked
	  cargo clippy -p sqlitex-graph --features rtok-import --all-targets --locked -- -D warnings
	  cargo test -p sqlitex-graph --features parallel --locked
	  cargo publish --dry-run -p abi-drift --locked
	  cargo publish --dry-run -p keychain-secret --locked
	  # injecta needs injecta-macros on crates.io first (exact path+version dep),
	  # so only the macros crate can dry-run until its first release.
	  cargo publish --dry-run -p injecta-macros --locked
	  cargo publish --dry-run -p sccache-r2 --locked
	  cargo publish --dry-run -p app-home --locked
	  cargo publish --dry-run -p shell-completions --locked
	  bash scripts/tests/release-current.sh
	  # A host with its own secret store and HTTP stack (Mailune) builds llm-http without
	  # its default features, so that build is tested and must not link the crates those
	  # features gate. The workspace run above only sees default features.
	  cargo test -p llm-http --no-default-features --locked
	  cargo clippy -p llm-http --no-default-features --all-targets --locked -- -D warnings
	  cargo test -p llm-http --no-default-features --features test-util --locked
	  if cargo tree -p llm-http --no-default-features -e normal --target all --prefix none --locked \\
	    | grep -E '^(keyring|reqwest|eventsource-stream) v'; then
	    echo "llm-http --no-default-features links a crate its features gate" >&2
	    exit 1
	  fi
	  # sqlitex-compress (rust/sqlitex/sqlitex-compress/plan.md): every algorithm is an
	  # opt-in feature, so all 8 combinations must test and lint, and the no-feature build
	  # must link none of the codecs.
	  for f in "" brotli zstd lz4 brotli,zstd brotli,lz4 zstd,lz4 brotli,zstd,lz4; do
	    echo "::group::sqlitex-compress features=[$f]"
	    cargo test -p sqlitex-compress --no-default-features --features "$f" --locked
	    cargo clippy -p sqlitex-compress --no-default-features --features "$f" --all-targets --locked -- -D warnings
	    echo "::endgroup::"
	  done
	  if cargo tree -p sqlitex-compress --no-default-features -e normal --target all --prefix none --locked \\
	    | grep -E '^(brotli|zstd|lz4_flex) v'; then
	    echo "sqlitex-compress without features links a codec" >&2
	    exit 1
	  fi
	  # Mailune's browser build: llm-wire and the slim llm-http must compile for wasm.
	  cargo build -p llm-wire --target wasm32-unknown-unknown --locked
	  cargo build -p llm-http --no-default-features --target wasm32-unknown-unknown --locked
	  cargo publish --dry-run -p atomic-replace --locked
	  # plugwright (rust/plugwright/AGENTS.md): a native-only host must not pull the Wasm
	  # crates, the guest SDK must lint for Wasm, and the performance cases run once without
	  # budgets. The wasmer adapter has its own lockfile: `mise run test-wasmer` there.
	  cargo clippy -p plugwright-loader --no-default-features --all-targets --locked -- -D warnings
	  cargo clippy -p plugwright-sdk -p wasm-hello --target wasm32-unknown-unknown --locked -- -D warnings
	  cargo test -p plugwright-host --benches --locked
	  # iOS and Android hosts turn on `pulley` (wasmtime's interpreter); the workspace run
	  # above only sees default features.
	  cargo test -p wasm-plugin-host -p plugwright-extism \\
	    --features wasm-plugin-host/pulley,plugwright-extism/pulley --locked
	  cargo clippy -p wasm-plugin-host -p plugwright-extism \\
	    --features wasm-plugin-host/pulley,plugwright-extism/pulley --all-targets --locked -- -D warnings
	  # The first step of plugwright's release order (README); the rest need these on crates.io.
	  cargo publish --dry-run -p plugwright-abi --locked
	  cargo publish --dry-run -p plugwright-macros --locked
	  cargo publish --dry-run -p plugwright-packages --locked
	  cargo publish --dry-run -p plugwright-sandbox --locked
	fi
	"""

_clippy: "cargo clippy --workspace --all-targets --locked -- -D warnings"

_sccacheStats: {
	name: "sccache stats"
	if:   "always() && env.RUSTC_WRAPPER != ''"
	run:  "sccache --show-stats || true"
}

// The jobs of the first stage.
_linters: ["commits", "plan", "fmt", "clippy", "jactionlint", "cue", "codeql", "semgrep"]

// clippy, check and tests per target: Linux x86_64 and aarch64, macOS aarch64, Windows x86_64.
// Intel macOS is not supported. Each target builds and tests on its own runner.
_rustTarget: {
	name:              "rust / ${{ matrix.target }}"
	"runs-on":         "${{ matrix.os }}"
	"timeout-minutes": 60
	env: TARGET: "${{ matrix.target }}"
	defaults: run: shell: "bash"
	steps: [
		for step in _rustSetup {step},
		{
			// The `clippy` job did this one.
			name: "clippy"
			if:   "matrix.target != 'x86_64-unknown-linux-gnu'"
			run:  _clippy
		},
		{name: "check", run: "cargo check --workspace --all-targets --locked"},
		{
			name: "tests skipped (SKIP_CI_TESTS)"
			if:   _testsSkipped
			run:  "echo \"::notice title=SKIP_CI_TESTS::tests skipped by SKIP_CI_TESTS\""
		},
		{name: "test", if: _testsRun, run: _testCommand},
		_sccacheStats,
	]
	...
}

workflows: ci: {
	name: "ci"
	on: {
		push: branches:      ["main"]
		pull_request: types: pipeline.#PullRequestTypes
		schedule:          [{cron: "17 4 * * 1"}]
		workflow_dispatch: {}
	}
	// A pull request and the manual runs of its branch share a group. Runs of main wait in a queue.
	concurrency: pipeline.#Concurrency & {"cancel-in-progress": "${{ github.ref != 'refs/heads/main' }}"}
	env: {
		CARGO_TERM_COLOR: "always"
		// mise installs only what each job names; nothing else from mise.toml on demand.
		MISE_AUTO_INSTALL: "false"
	}
	permissions: contents: "read"

	jobs: {
		// release-plz derives the next version and the changelog from these messages, so a pull
		// request's subjects are linted here. Pushes to main skip this: every commit there arrived
		// through a pull request that already passed it. A manual run compares with the default branch.
		commits: {
			name:              "commits"
			if:                "github.event_name == 'workflow_dispatch' || (github.event_name == 'pull_request' && !github.event.pull_request.draft)"
			"runs-on":         "ubuntu-latest"
			"timeout-minutes": 10
			permissions:       pipeline.#StopPermissions
			steps: [
				shared.#Checkout & {with: {"fetch-depth": 0, "persist-credentials": false}},
				{
					name: "Conventional commits"
					env: BASE_REF: "${{ github.base_ref || github.event.repository.default_branch }}"
					run: """
						base="origin/$BASE_REF"
						# A range that does not resolve must be an error: rev-list would
						# print nothing, the loop would see no commits, and a broken check
						# would pass itself.
						git rev-parse -q --verify "$base^{commit}" > /dev/null \\
						  || { echo "base branch $base not found" >&2; exit 1; }
						echo "linting $(git rev-list --count --no-merges "$base..HEAD") commit(s) from $base"
						bad=0
						for sha in $(git rev-list --no-merges --reverse "$base..HEAD"); do
						  subject=$(git log -1 --format=%s "$sha")
						  # Same passthrough as ketch: git writes reverts in its own format,
						  # not as conventional commits.
						  case "$subject" in
						    "Revert "*) continue ;;
						  esac
						  echo "checking $sha: $subject"
						  if ! printf '%s' "$subject" | grep -qE '^(feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)(\\(.+\\))?!?: .+'; then
						    echo "not a conventional commit: $sha $subject" >&2
						    bad=1
						  fi
						done
						exit $bad
						"""
				},
				pipeline.#StopRun,
			]
		}

		// The Rust pin every Rust job checks against: mise.toml, which must agree with
		// rust-toolchain.toml.
		plan: {
			name:              "rust / plan"
			if:                pipeline.#NotDraft
			"runs-on":         "ubuntu-latest"
			"timeout-minutes": 5
			permissions:       pipeline.#StopPermissions
			outputs: rust: "${{ steps.pin.outputs.rust }}"
			steps: [
				shared.#Checkout & {with: "persist-credentials": false},
				{
					name: "Read the Rust pin"
					id:   "pin"
					run: """
						python3 - <<'PY' >> "$GITHUB_OUTPUT"
						import sys
						import tomllib

						with open("mise.toml", "rb") as f:
						    rust = tomllib.load(f)["tools"]["rust"]
						mise = rust["version"] if isinstance(rust, dict) else rust
						with open("rust-toolchain.toml", "rb") as f:
						    channel = tomllib.load(f)["toolchain"]["channel"]
						if mise != channel:
						    sys.exit(f"mise.toml pins Rust {mise}, rust-toolchain.toml {channel}")
						print(f"rust={mise}")
						PY
						"""
				},
				pipeline.#StopRun,
			]
		}

		fmt: {
			name:              "rust / fmt"
			needs:             ["plan"]
			"runs-on":         "ubuntu-latest"
			"timeout-minutes": 15
			permissions:       pipeline.#StopPermissions
			steps: [
				shared.#Checkout & {with: "persist-credentials": false},
				shared.#MiseInstall & {with: install_args: "rust"},
				_pinnedRust,
				{run: "cargo fmt --all --check"},
				pipeline.#StopRun,
			]
		}

		// clippy of the Linux x86_64 build, before any test starts. The other targets compile other
		// code, so their jobs below run clippy too.
		clippy: {
			name:              "rust / clippy"
			needs:             ["plan"]
			"runs-on":         "ubuntu-latest"
			"timeout-minutes": 60
			permissions:       pipeline.#StopPermissions
			env: TARGET: "x86_64-unknown-linux-gnu"
			defaults: run: shell: "bash"
			steps: [
				for step in _rustSetup {step},
				{name: "clippy", run: _clippy},
				_sccacheStats,
				pipeline.#StopRun,
			]
		}

		// Check and tests on Linux. `commits` is skipped on pushes, so `needs` alone would skip this
		// job there.
		rust: _rustTarget & {
			needs: _linters
			if:    "!failure() && !cancelled() && (\(pipeline.#NotDraft))"
			strategy: {
				"fail-fast": true
				matrix: include: [
					{os: "ubuntu-latest", target: "x86_64-unknown-linux-gnu"},
					{os: "ubuntu-24.04-arm", target: "aarch64-unknown-linux-gnu"},
				]
			}
		}

		// macOS and Windows, only after Linux passed.
		"rust-desktop": _rustTarget & {
			needs: ["plan", "rust"]
			if:    "!cancelled() && needs.rust.result == 'success'"
			strategy: {
				"fail-fast": true
				matrix: include: [
					{os: "macos-latest", target: "aarch64-apple-darwin"},
					{os: "windows-latest", target: "x86_64-pc-windows-msvc"},
				]
			}
		}

		// The workflow lint the pre-push hook (hk.pkl) runs, with .github/arbitre.yaml and its
		// baseline. install_args keeps it to the lint tools mise.toml pins.
		jactionlint: {
			name:              "jactionlint"
			if:                pipeline.#NotDraft
			"runs-on":         "ubuntu-latest"
			"timeout-minutes": 10
			permissions:       pipeline.#StopPermissions
			steps: [
				shared.#Checkout & {with: "persist-credentials": false},
				shared.#MiseInstall & {with: install_args: "github:jdx/arbitre shellcheck"},
				{run: "arbitre --color"},
				{name: "Release helper tests", run: "python3 .github/scripts/test_release.py"},
				pipeline.#StopRun,
			]
		}

		// The generated YAML must match ci/cue.
		cue: pipeline.#Generated & {
			#stopRun: true
			name:     "cue"
		}

		// Actions covers the workflows; Rust is extracted from source (build-mode none).
		codeql: {
			name:              "codeql / ${{ matrix.language }}"
			if:                pipeline.#NotDraft
			"runs-on":         "ubuntu-latest"
			"timeout-minutes": 60
			permissions: {
				contents:          "read"
				actions:           "write"
				"security-events": "write"
			}
			strategy: {
				"fail-fast": true
				matrix: language: ["actions", "rust"]
			}
			steps: [
				shared.#Checkout & {with: "persist-credentials": false},
				{
					uses: shared.#Actions.codeqlInit.ref
					with: {
						languages:    "${{ matrix.language }}"
						"build-mode": "none"
						queries:      "security-and-quality"
					}
				},
				{uses: shared.#Actions.codeqlAnalyze.ref, with: category: "/language:${{ matrix.language }}"},
				pipeline.#StopRun,
			]
		}

		semgrep: {
			name:              "semgrep"
			if:                pipeline.#NotDraft
			"runs-on":         "ubuntu-latest"
			"timeout-minutes": 30
			permissions: {
				contents:          "read"
				actions:           "write"
				"security-events": "write"
			}
			container: image: _semgrepImage
			steps: [
				shared.#Checkout & {with: "persist-credentials": false},
				{name: "Semgrep scan", run: "semgrep scan --config p/default --sarif --output semgrep.sarif --metrics off"},
				{
					// Code scanning shows suppressed results as open alerts; drop them before upload.
					name: "Drop nosemgrep-suppressed results"
					if:   "always() && hashFiles('semgrep.sarif') != ''"
					run: """
						python3 - <<'PY'
						import json

						with open("semgrep.sarif", encoding="utf-8") as f:
						    sarif = json.load(f)
						dropped = 0
						for run in sarif.get("runs", []):
						    results = run.get("results", [])
						    kept = [r for r in results if not r.get("suppressions")]
						    dropped += len(results) - len(kept)
						    run["results"] = kept
						with open("semgrep.sarif", "w", encoding="utf-8") as f:
						    json.dump(sarif, f)
						print(f"dropped {dropped} nosemgrep-suppressed result(s)")
						PY
						"""
				},
				{
					uses: shared.#Actions.codeqlSarif.ref
					if:   "always() && hashFiles('semgrep.sarif') != ''"
					with: {
						sarif_file: "semgrep.sarif"
						category:   "semgrep"
					}
				},
				pipeline.#StopRun,
			]
		}

		// Required by the protect-main ruleset under the name the old reusable pipeline produced.
		// GitHub counts a skipped job as passed, so this job fails unless every job above succeeded.
		// Only `commits` may be skipped, on pushes and scheduled runs.
		gate: {
			name:              "pipeline / gate"
			"runs-on":         "ubuntu-latest"
			"timeout-minutes": 5
			needs:             [for j in _linters {j}, "rust", "rust-desktop"]
			if:                "always() && (\(pipeline.#NotDraft))"
			steps: [{
				name: "Required jobs passed"
				env: {
					NEEDS:        "${{ toJSON(needs) }}"
					COMMITS_SKIP: "${{ github.event_name == 'push' || github.event_name == 'schedule' }}"
				}
				run: """
					bad=$(jq -r --arg skip "$COMMITS_SKIP" '
					  to_entries[]
					  | select(.value.result != "success")
					  | select((.key == "commits" and .value.result == "skipped" and $skip == "true") | not)
					  | "\\(.key): \\(.value.result)"' <<<"$NEEDS")
					if [ -n "$bad" ]; then
					  echo "$bad"
					  echo "::error::a required job did not succeed"
					  exit 1
					fi
					"""
			}]
		}

		"manual-result": pipeline.#ManualResult & {
			needs: [for j in _linters {j}, "rust", "rust-desktop", "gate"]
			with: {
				required: """
					pipeline / gate=gate
					rust / plan=plan
					rust / fmt=fmt
					rust / x86_64-unknown-linux-gnu=rust
					rust / aarch64-unknown-linux-gnu=rust
					rust / aarch64-apple-darwin=rust-desktop
					rust / x86_64-pc-windows-msvc=rust-desktop
					commits=commits
					"""
			}
		}
	}
}
