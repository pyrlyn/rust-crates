package ci

import (
	shared "github.com/pyrlyn/ci/steps"
)

// The only way to a release, and the only thing that creates a `<package>-v*` tag. One run
// releases the one crate named by `package`: any workspace crate that is not `publish = false`.
// Run it for a crate only after the workspace crates it depends on are on crates.io (README,
// "Release order"); the `package` job below refuses otherwise.
//
// The work is done by .github/scripts/bump.sh, which .github/scripts/test_release.py tests:
//
// - `prepare` writes the version commit: `release-plz update -p <package>` (release-plz.toml)
//   takes the next version and the CHANGELOG.md section from the conventional commits since the
//   last tag. It fails when the version or the changelog of another crate changed. The commit goes
//   to `release/bump-<package>` and into a pull request opened with RELEASE_PLZ_TOKEN, so the
//   pull request's own ci.yml runs, and the step waits until that run is green.
// - `land` rebase-merges the pull request with GITHUB_TOKEN and reads back the commit on main.
// - `tag` tags that commit, creates a draft release with the crate's changelog section and
//   starts release.yml on the tag (gate, crates.io, publish the draft).
//
// Red checks, a timeout or a failed merge close the pull request: no tag, no release. `dry-run`
// stops after the checks and closes it too.
workflows: bump: {
	name: "Bump and release"
	on: workflow_dispatch: inputs: {
		package: {
			description: "the workspace crate to release, e.g. file-backup"
			required:    true
			type:        "string"
		}
		prerelease: {
			description: "semver prerelease suffix, e.g. alpha.1 (empty: a normal release through release-plz)"
			default:     ""
			type:        "string"
		}
		level: {
			description: "prerelease only: how far past the last released version (a never-released crate keeps its version)"
			default:     "patch"
			type:        "choice"
			options:     ["patch", "minor", "major"]
		}
		"dry-run": {
			description: "open the version pull request and wait for its checks, then close it"
			default:     false
			type:        "boolean"
		}
		"release-untagged-head": {
			description: "release the untagged version already on main (nothing to commit) as it stands"
			default:     false
			type:        "boolean"
		}
	}
	permissions: contents: "read"
	// One release at a time: every release moves main under the others.
	concurrency: {
		group:                "bump"
		"cancel-in-progress": false
	}
	jobs: {
		// A typo or a `publish = false` crate fails here, before a pull request is
		// opened; a crate whose workspace dependencies are not on crates.io yet too.
		package: {
			"runs-on":         "ubuntu-latest"
			"timeout-minutes": 10
			defaults: run: shell: "bash"
			outputs: {
				package:   "${{ steps.crate.outputs.package }}"
				changelog: "${{ steps.crate.outputs.changelog }}"
			}
			steps: [{
				uses: shared.#Actions.checkout.ref
				with: "persist-credentials": false
			}, {
				name: "Is the crate releasable?"
				id:   "crate"
				env: PACKAGE: "${{ inputs.package }}"
				run: #".github/scripts/release-crate.sh "$PACKAGE" >> "$GITHUB_OUTPUT""#
			}]
		}

		bump: {
			needs:     "package"
			"runs-on": "ubuntu-latest"
			permissions: {
				contents:        "write" // the tag and the release; delete the bump branch
				"pull-requests": "write" // merge or close the version pull request
				actions:         "write" // start release.yml, and ci.yml for release-untagged-head
			}
			defaults: run: shell: "bash"
			env: {
				DEFAULT_BRANCH: "${{ github.event.repository.default_branch }}"
				PACKAGE:        "${{ needs.package.outputs.package }}"
				CHANGELOG:      "${{ needs.package.outputs.changelog }}"
			}
			steps: [{
				// Rust comes from rust-toolchain.toml.
				uses: shared.#Actions.checkout.ref
				with: {
					"fetch-depth":         0 // release-plz reads the commits since the last tag
					"persist-credentials": false
				}
			}, {
				uses: pins.installAction.ref
				with: tool: "release-plz@0.3.169"
			}, {
				name: "Version pull request"
				id:   "prepare"
				env: _tokens & {
					LEVEL:         "${{ inputs.level }}"
					PRERELEASE:    "${{ inputs.prerelease }}"
					UNTAGGED_HEAD: "${{ inputs.release-untagged-head }}"
				}
				run: ".github/scripts/bump.sh prepare"
			}, {
				name: "Merge"
				id:   "land"
				if:   "!inputs.dry-run"
				env: _tokens & {
					MODE:   "${{ steps.prepare.outputs.mode }}"
					PR:     "${{ steps.prepare.outputs.pr }}"
					BRANCH: "${{ steps.prepare.outputs.branch }}"
					HEAD:   "${{ steps.prepare.outputs.head }}"
					BASE:   "${{ steps.prepare.outputs.base }}"
				}
				run: ".github/scripts/bump.sh land"
			}, {
				name: "Tag, draft release and release.yml"
				if:   "!inputs.dry-run"
				env: _tokens & {
					SHA:     "${{ steps.land.outputs.sha }}"
					TAG:     "${{ steps.prepare.outputs.tag }}"
					VERSION: "${{ steps.prepare.outputs.version }}"
				}
				run: ".github/scripts/bump.sh tag"
			}, {
				name: "Close the pull request that did not land"
				if:   "always() && steps.prepare.outputs.pr != '' && steps.land.outputs.sha == ''"
				env: _tokens & {
					PR:     "${{ steps.prepare.outputs.pr }}"
					BRANCH: "${{ steps.prepare.outputs.branch }}"
				}
				run: ".github/scripts/bump.sh abandon"
			}]
		}

		"notify-failure": _notifyFailure & {
			needs: ["package", "bump"]
			if:    "always() && needs.bump.result == 'failure'"
			#what: "${{ needs.package.outputs.package }}"
		}
	}
}

// The tokens of bump.sh, for the steps that run it and no other.
_tokens: {
	GH_TOKEN:   "${{ github.token }}"
	PUSH_TOKEN: "${{ secrets.RELEASE_PLZ_TOKEN || github.token }}"
	...
}

// A failed release opens an issue labelled `release-failure`, or comments on the open one.
_notifyFailure: {
	#what:             string
	"runs-on":         "ubuntu-latest"
	"timeout-minutes": 5
	permissions: {
		contents: "read"
		issues:   "write"
	}
	steps: [{
		uses: shared.#Actions.checkout.ref
		with: "persist-credentials": false
	}, {
		name: "Open or update the release-failure issue"
		env: {
			GH_TOKEN: "${{ github.token }}"
			NEEDS:    "${{ toJSON(needs) }}"
			WHAT:     #what
		}
		run: #".github/scripts/notify-release-failure.sh "$WHAT""#
	}]
	...
}
