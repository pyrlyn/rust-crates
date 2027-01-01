"""Release-helper contracts without a registry, credentials, or a publish."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


SCRIPTS = Path(__file__).resolve().parent


class ReleaseHelpers(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.metadata = self.root / "metadata.json"
        self.package = {
            "name": "demo",
            "version": "1.2.3",
            "manifest_path": str(self.root / "rust/demo/Cargo.toml"),
            "publish": None,
            "dependencies": [],
        }
        cargo = self.root / "cargo"
        cargo.write_text('#!/bin/sh\ncat "$RELEASE_TEST_METADATA"\n')
        cargo.chmod(0o755)

    def release(self, *args):
        self.metadata.write_text(json.dumps({
            "workspace_root": str(self.root), "packages": [self.package]
        }))
        return subprocess.run(
            ["bash", str(SCRIPTS / "release-crate.sh"), *args],
            env={**os.environ, "PATH": f'{self.root}{os.pathsep}{os.environ["PATH"]}',
                 "RELEASE_TEST_METADATA": str(self.metadata)},
            capture_output=True, text=True, check=False,
        )

    def test_crate_changelog_is_resolved_under_rust(self):
        result = self.release("demo", "1.2.3")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("changelog=rust/demo/CHANGELOG.md\n", result.stdout)
        self.assertIn("version=1.2.3\n", result.stdout)

    def test_unknown_and_invalid_names_are_rejected(self):
        for name in ["missing", "../demo", "demo;exit"]:
            result = self.release(name)
            self.assertNotEqual(result.returncode, 0, result.stdout)

    def test_wrong_tag_version_is_rejected(self):
        result = self.release("demo", "1.2.4")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("does not match", result.stderr)

    def test_unpublishable_package_is_rejected(self):
        self.package["publish"] = []
        result = self.release("demo")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("not publishable", result.stderr)

    def test_versionless_runtime_dependency_is_rejected_but_dev_is_allowed(self):
        self.package["dependencies"] = [{
            "name": "helper", "source": None, "path": "/helper", "req": "*",
            "kind": "normal",
        }]
        result = self.release("demo")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("without a version", result.stderr)
        self.package["dependencies"][0]["kind"] = "dev"
        result = self.release("demo")
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_changelog_extracts_exact_version_and_prerelease(self):
        text = ("## [Unreleased]\nfuture\n## [1.2.30]\nwrong\n"
                "## [1.2.3-rc.1]\npreview\n## [1.2.3](link)\nreleased\n"
                "## [1.2.2]\nold\n")
        for version, expected in [("1.2.3", "released\n"),
                                  ("1.2.3-rc.1", "preview\n"), ("2.0.0", "")]:
            result = subprocess.run(
                ["bash", str(SCRIPTS / "changelog-section.sh"), version],
                input=text, capture_output=True, text=True, check=True,
            )
            self.assertEqual(result.stdout, expected)


# Stands in for `gh`. It keeps GitHub's side in state.json next to it and logs every call. The bare
# repository `origin.git` is the remote. `faults` in the state makes chosen calls misbehave.
FAKE_GH = r'''#!/usr/bin/env python3
import json, os, re, subprocess, sys
from pathlib import Path

root = Path(__file__).resolve().parent
state_file = root / "state.json"
state = json.loads(state_file.read_text())
args = sys.argv[1:]
line = " ".join(args)
state["log"].append(line)
token = os.environ["GH_TOKEN"]


def git(*a):
    return subprocess.run(["git", "-C", str(root / "origin.git"), *a], check=True,
                          capture_output=True, text=True).stdout.strip()


def option(name):
    return args[args.index(name) + 1]


def done(text="", code=0, error=""):
    state_file.write_text(json.dumps(state))
    if text:
        print(text)
    if error:
        print(error, file=sys.stderr)
    sys.exit(code)


def fault(name):
    if state["faults"].get(name, 0) > 0:
        state["faults"][name] -= 1
        return True
    return False


def start(sha, conclusion):
    state["starting"].append({"id": len(state["runs"]) + 1, "head_sha": sha,
                              "status": "completed", "conclusion": conclusion,
                              "html_url": "https://run"})


if args[0] == "api" and "release.yml" in line:
    done(state["release_workflow"])
if args[0] == "api" and "/runs?" in line:
    if fault("runs"):
        done(code=1, error="unexpected end of JSON input")
    sha = re.search(r"head_sha=([0-9a-f]+)", line).group(1)
    answer = json.dumps({"workflow_runs": [r for r in state["runs"] if r["head_sha"] == sha]})
    # A run that was just started shows up a moment later.
    state["runs"] += state["starting"]
    state["starting"] = []
    done(answer)
if args[0] == "api" and "git/refs" in line and "DELETE" in args:
    done(git("update-ref", "-d", "refs/heads/" + args[-1].split("/heads/")[1]))
if args[0] == "api" and args[1].endswith("git/refs"):
    if token in state["tag_denied"]:
        done(code=1, error="gh: Resource not accessible by integration (HTTP 403)")
    fields = dict(a.split("=", 1) for a in args if a.startswith(("ref=", "sha=")))
    done(git("update-ref", fields["ref"], fields["sha"]))
if args[:2] == ["pr", "list"]:
    done("\n".join(str(p["number"]) for p in state["prs"]
                   if p["state"] == "OPEN" and p["head"] == option("--head")))
if args[:2] == ["pr", "create"]:
    head = option("--head")
    number = 100 + len(state["prs"])
    state["prs"].append({"number": number, "head": head, "state": "OPEN",
                         "title": option("--title"), "token": token})
    if token == "pat":
        start(git("rev-parse", head), state["ci"])
    if fault("main_moves"):
        tree = git("rev-parse", "main^{tree}")
        git("update-ref", "refs/heads/main", git("commit-tree", tree, "-p", "main", "-m", "move"))
    done(f"https://github.com/o/r/pull/{number}")
if args[:2] in (["pr", "close"], ["pr", "merge"], ["pr", "view"]):
    pr = next(p for p in state["prs"] if p["number"] == int(args[2]))
    if args[1] == "close":
        pr["state"] = "CLOSED"
    if args[1] == "merge":
        # A rebase merge: the same tree on the tip of main, under a new SHA.
        tree = git("rev-parse", pr["head"] + "^{tree}")
        pr["sha"] = git("commit-tree", tree, "-p", "main", "-m", pr["title"] + " (landed)")
        git("update-ref", "refs/heads/main", pr["sha"])
        pr["state"] = "MERGED"
    done(pr.get("sha", "") if args[1] == "view" else "")
if args[:2] == ["workflow", "run"]:
    if args[2] == "ci.yml":
        start(git("rev-parse", option("--ref")), state["ci"])
    done()
if args[:2] == ["release", "create"]:
    state["notes"] = Path(option("--notes-file")).read_text()
    done()
if args[:2] == ["issue", "list"]:
    done(json.dumps(state["issues"]))
if args[0] == "issue":
    done()
done(code=2, error="unexpected call: gh " + line)
'''

# Reads the two crates of the fixture; enough of `cargo metadata` for the scripts.
FAKE_CARGO = r'''#!/usr/bin/env python3
import json, re
from pathlib import Path
print(json.dumps({"packages": [
    {"name": p.parent.name, "version": re.search(r'version = "(.*)"', p.read_text()).group(1)}
    for p in sorted(Path("rust").glob("*/Cargo.toml"))]}))
'''

# `release-plz update` bumps every crate, `-p <crate>` one. RELEASE_PLZ_SLOPPY ignores the `-p`.
FAKE_RELEASE_PLZ = r'''#!/usr/bin/env python3
import os, sys
from pathlib import Path
assert sys.argv[1] == "update", sys.argv
only = sys.argv[3] if sys.argv[2:3] == ["-p"] and not os.environ.get("RELEASE_PLZ_SLOPPY") else None
for manifest in Path("rust").glob("*/Cargo.toml"):
    if only in (None, manifest.parent.name) and not os.environ.get("RELEASE_PLZ_IDLE"):
        manifest.write_text(manifest.read_text().replace("0.1.0", "0.1.1"))
        (manifest.parent / "CHANGELOG.md").write_text("## [0.1.1]\n\n- a fix\n\n## [0.1.0]\n")
'''


class Bump(unittest.TestCase):
    """bump.sh against a local remote and a fake GitHub: what bump.yml does, step by step."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.repo = self.root / "repo"
        for name, text in [("gh", FAKE_GH), ("cargo", FAKE_CARGO),
                           ("release-plz", FAKE_RELEASE_PLZ)]:
            (self.root / name).write_text(text)
            (self.root / name).chmod(0o755)
        self.env = {
            **os.environ, "PATH": f'{self.root}{os.pathsep}{os.environ["PATH"]}',
            "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.com",
            "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.com",
            "GITHUB_REPOSITORY": "o/r", "GITHUB_SERVER_URL": "https://github.com",
            "GITHUB_RUN_ID": "1", "GITHUB_RUN_ATTEMPT": "1", "GITHUB_SHA": "abc",
            "GITHUB_WORKFLOW": "Bump and release", "GITHUB_TRIGGERING_ACTOR": "someone",
            "GH_TOKEN": "job", "PUSH_TOKEN": "pat", "DEFAULT_BRANCH": "main",
            "PACKAGE": "one", "CHANGELOG": "rust/one/CHANGELOG.md",
            "LEVEL": "patch", "PRERELEASE": "", "UNTAGGED_HEAD": "false",
            "POLL_SECONDS": "0", "CI_TIMEOUT_SECONDS": "20",
        }
        self.git("init", "-q", "--bare", "-b", "main", str(self.root / "origin.git"), cwd=self.root)
        self.git("init", "-q", "-b", "main", str(self.repo), cwd=self.root)
        for crate in ["one", "two"]:
            (self.repo / "rust" / crate).mkdir(parents=True)
            (self.repo / "rust" / crate / "Cargo.toml").write_text(
                f'[package]\nname = "{crate}"\nversion = "0.1.0"\n')
        shutil.copytree(SCRIPTS, self.repo / ".github/scripts",
                        ignore=shutil.ignore_patterns("__pycache__"))
        shutil.copytree(SCRIPTS.parents[1] / "scripts", self.repo / "scripts")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "feat: two crates")
        self.git("remote", "add", "origin", str(self.root / "origin.git"))
        self.git("push", "-q", "origin", "main")
        self.base = self.remote("main")
        self.set_state(log=[], prs=[], runs=[], starting=[], issues=[], faults={}, tag_denied=[],
                       ci="success", release_workflow="active")

    def git(self, *args, cwd=None):
        return subprocess.run(["git", *args], cwd=cwd or self.repo, env=self.env, check=True,
                              capture_output=True, text=True).stdout.strip()

    def remote(self, ref):
        """The commit of a ref of the remote, or an empty string."""
        return self.git("ls-remote", str(self.root / "origin.git"), ref).split("\t")[0]

    @property
    def state(self):
        return json.loads((self.root / "state.json").read_text())

    def set_state(self, **changes):
        path = self.root / "state.json"
        old = json.loads(path.read_text()) if path.exists() else {}
        path.write_text(json.dumps({**old, **changes}))

    def add_run(self, conclusion, status="completed"):
        runs = self.state["runs"]
        runs.append({"id": len(runs) + 1, "head_sha": self.base, "status": status,
                     "conclusion": conclusion, "html_url": "https://run"})
        self.set_state(runs=runs)

    def step(self, name, **env):
        """Runs one step; its outputs become upper-case variables of the next ones."""
        output = self.root / "output"
        output.write_text("")
        result = subprocess.run(
            ["bash", ".github/scripts/bump.sh", name], cwd=self.repo,
            env={**self.env, **env, "GITHUB_OUTPUT": str(output)},
            capture_output=True, text=True, check=False)
        for line in output.read_text().splitlines():
            key, value = line.split("=", 1)
            self.env[key.upper()] = value
        return result

    def ok(self, name, **env):
        result = self.step(name, **env)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        return result

    def refused(self, name, message, **env):
        result = self.step(name, **env)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn(message, result.stdout)

    def test_a_release_changes_and_tags_only_its_crate(self):
        self.ok("prepare")
        changed = self.git("diff", "--name-only", self.base, self.env["HEAD"]).split()
        self.assertEqual(changed, ["rust/one/CHANGELOG.md", "rust/one/Cargo.toml"])
        self.assertEqual(self.state["prs"][0]["title"], "chore: release one-v0.1.1")
        self.assertEqual(self.state["prs"][0]["token"], "pat")
        self.assertEqual(self.remote("main"), self.base)

        self.ok("land")
        self.ok("tag")
        self.assertNotEqual(self.env["SHA"], self.env["HEAD"])
        self.assertEqual(self.remote("main"), self.env["SHA"])
        self.assertEqual(self.remote("refs/tags/one-v0.1.1"), self.env["SHA"])
        self.assertEqual(self.remote("refs/heads/release/bump-one"), "")
        self.assertIn("- a fix", self.state["notes"])
        self.assertIn("Dev build", self.state["notes"])
        self.assertEqual(self.state["log"][-1],
                         "workflow run release.yml -R o/r --ref one-v0.1.1 -f tag=one-v0.1.1")

    def test_a_version_step_that_touches_another_crate_is_refused(self):
        self.refused("prepare", "version of other crates", RELEASE_PLZ_SLOPPY="1")
        self.assertEqual(self.state["prs"], [])
        self.assertEqual(self.remote("refs/heads/release/bump-one"), "")

    def test_a_dry_run_leaves_no_pull_request_branch_or_tag(self):
        self.ok("prepare")
        self.ok("abandon")
        self.assertEqual(self.state["prs"][0]["state"], "CLOSED")
        self.assertEqual(self.remote("refs/heads/release/bump-one"), "")
        self.assertEqual(self.remote("main"), self.base)
        self.assertEqual(self.git("ls-remote", "--tags", "origin"), "")

    def test_red_checks_stop_the_release(self):
        self.set_state(ci="failure")
        self.refused("prepare", "ci.yml ended with failure")
        self.assertNotIn("MODE", self.env)
        self.assertEqual(self.env["PR"], "100")  # `abandon` closes it

    def test_an_api_error_while_waiting_is_not_a_failed_check(self):
        self.set_state(faults={"runs": 2})
        self.ok("prepare")
        self.assertEqual(self.env["MODE"], "pr")

    def test_main_that_moves_during_the_checks_starts_over(self):
        self.set_state(faults={"main_moves": 1})
        self.ok("prepare")
        self.assertEqual([p["state"] for p in self.state["prs"]], ["CLOSED", "OPEN"])
        self.assertEqual(self.env["PR"], "101")
        self.assertEqual(self.env["BASE"], self.remote("main"))
        self.ok("land")

    def test_without_the_release_token_ci_is_started_by_hand(self):
        self.ok("prepare", PUSH_TOKEN="job")
        self.assertIn("workflow run ci.yml -R o/r --ref release/bump-one", self.state["log"])

    def test_a_landed_commit_that_was_not_tested_gets_no_tag(self):
        self.ok("prepare")
        moved = self.git("commit-tree", f"{self.base}^{{tree}}", "-p", self.base, "-m", "move")
        self.git("push", "-q", "origin", f"{moved}:refs/heads/main")
        self.refused("land", "gets no tag")

    def test_an_existing_tag_and_a_disabled_release_workflow_are_refused(self):
        self.git("push", "-q", "origin", "main:refs/tags/one-v0.1.1")
        self.refused("prepare", "one-v0.1.1 already exists")
        self.set_state(release_workflow="disabled_manually")
        self.refused("prepare", "release.yml is disabled")

    def test_an_untagged_version_needs_the_explicit_input(self):
        self.refused("prepare", "Run again with release-untagged-head", RELEASE_PLZ_IDLE="1")

    def test_an_untagged_version_reuses_a_green_run_of_main(self):
        self.add_run("success")
        self.ok("prepare", UNTAGGED_HEAD="true")
        self.assertNotIn("workflow run", " ".join(self.state["log"]))
        self.ok("land")
        self.ok("tag")
        self.assertEqual(self.remote("refs/tags/one-v0.1.0"), self.base)
        self.assertIn("--generate-notes", " ".join(self.state["log"]))

    def test_an_untagged_version_is_not_judged_by_a_cancelled_older_run(self):
        self.add_run("cancelled")
        self.ok("prepare", UNTAGGED_HEAD="true")
        self.assertIn("workflow run ci.yml -R o/r --ref main", self.state["log"])
        self.assertEqual(self.env["MODE"], "head")

    def test_a_tag_refused_to_the_job_token_is_made_with_the_release_token(self):
        self.add_run("success")
        self.set_state(tag_denied=["job"])
        self.ok("prepare", UNTAGGED_HEAD="true")
        self.ok("land")
        self.ok("tag")
        self.assertEqual(self.remote("refs/tags/one-v0.1.0"), self.base)
        self.set_state(tag_denied=["job", "pat"])
        self.refused("tag", "changes .github/workflows")

    def notify(self, what):
        subprocess.run(["bash", ".github/scripts/notify-release-failure.sh", what], cwd=self.repo,
                       env={**self.env, "NEEDS": json.dumps({"bump": {"result": "failure"}})},
                       check=True, capture_output=True, text=True)
        return self.state["log"][-1]

    def test_a_failure_opens_one_issue_per_crate(self):
        call = self.notify("one")
        self.assertTrue(call.startswith("issue create -R o/r --label release-failure"), call)
        self.assertIn("Failed jobs: bump", call)
        self.set_state(issues=[{"number": 7, "body": "x\n<!-- release-failure ref=one -->"}])
        self.assertTrue(self.notify("one").startswith("issue comment 7 "))
        self.assertTrue(self.notify("one-more").startswith("issue create "))


if __name__ == "__main__":
    unittest.main()
