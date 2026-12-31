#!/usr/bin/env bash
# The steps of bump.yml: one run releases one workspace crate.
#
#   prepare  write the version commit of $PACKAGE, open its pull request and wait for ci.yml
#   land     rebase-merge that pull request and check that main got exactly what was tested
#   tag      tag the landed commit, create the draft release and start release.yml on the tag
#   abandon  close the pull request and delete its branch
#
# Each step writes what the next one needs to $GITHUB_OUTPUT; bump.yml passes it on as variables:
# prepare: version, tag, base, head, mode (pr | head), pr, branch. land: sha.
#
# Settings: PACKAGE, CHANGELOG (its path in the repository), LEVEL and PRERELEASE (see
# scripts/prerelease.sh), UNTAGGED_HEAD, DEFAULT_BRANCH. GH_TOKEN is the job's GITHUB_TOKEN.
# PUSH_TOKEN is RELEASE_PLZ_TOKEN: a pull request opened with GITHUB_TOKEN starts no CI.
# POLL_SECONDS and CI_TIMEOUT_SECONDS are there for the tests.
# shellcheck disable=SC2153 # the upper-case names are those outputs, not misspelt locals
set -euo pipefail

readonly max_attempts=3
poll="${POLL_SECONDS:-30}"
timeout="${CI_TIMEOUT_SECONDS:-7200}"
repo="${GITHUB_REPOSITORY:?}"

fail() {
  echo "::error::$*"
  exit 1
}

output() {
  printf '%s\n' "$@" >> "$GITHUB_OUTPUT"
}

remote_head() {
  git ls-remote origin "refs/heads/$DEFAULT_BRANCH" | cut -f1
}

# git with the token of `gh`, which never shows up in a command line or in .git/config.
push() {
  GH_TOKEN="$PUSH_TOKEN" git -c credential.helper= -c credential.helper='!gh auth git-credential' \
    push --quiet "$@"
}

# "<id> <status> <conclusion> <url>" of the newest ci.yml run of a commit that is newer than run
# `after`; prints nothing when there is none.
newest_run() {
  local sha="$1" after="$2"
  gh api "repos/$repo/actions/workflows/ci.yml/runs?head_sha=$sha&per_page=50" \
    | jq -r --argjson after "$after" '[.workflow_runs[] | select(.id > $after)] | max_by(.id)
        // empty | "\(.id) \(.status) \(.conclusion // "none") \(.html_url)"'
}

# Waits for the newest ci.yml run of a commit. ci.yml holds every check main requires, and its
# result counts jobs that a check run of the same name from a cancelled older run would hide.
wait_ci() {
  local sha="$1" after="$2" deadline=$((SECONDS + timeout)) id status conclusion url state=""
  while :; do
    id="" status="" conclusion="" url=""
    # An API call that fails says nothing about the checks: ask again until the deadline.
    read -r id status conclusion url < <(newest_run "$sha" "$after" || echo "- unreadable") || true
    if [ "$status" = completed ]; then
      [ "$conclusion" = success ] || fail "ci.yml ended with $conclusion on $sha: $url"
      echo "ci.yml is green on $sha: $url"
      return
    fi
    if [ "$state" != "$id $status" ]; then
      state="$id $status"
      echo "waiting for ci.yml on $sha: ${status:-not started} $url"
    fi
    [ "$SECONDS" -lt "$deadline" ] || fail "timed out waiting for ci.yml on $sha (${status:-no run})"
    sleep "$poll"
  done
}

# `<crate> <version>` of every workspace crate except $PACKAGE.
other_versions() {
  cargo metadata --no-deps --format-version 1 \
    | jq -r --arg p "$PACKAGE" '.packages[] | select(.name != $p) | "\(.name) \(.version)"' | sort
}

# Makes at most one commit on top of $1 and prints nothing but progress; sets `version`.
version_step() {
  local base="$1" before after others out
  before="$(other_versions)"
  out="$(mktemp)"
  if [ -n "$PRERELEASE" ]; then
    GITHUB_OUTPUT="$out" bash scripts/prerelease.sh "$LEVEL" "$PRERELEASE" "$PACKAGE"
  elif [ "$UNTAGGED_HEAD" = true ]; then
    GITHUB_OUTPUT="$out" bash scripts/release-current.sh "$LEVEL" "$PACKAGE"
  else
    release-plz update -p "$PACKAGE"
    cargo metadata --no-deps --format-version 1 \
      | jq -er --arg p "$PACKAGE" '.packages[] | select(.name == $p) | "version=\(.version)"' > "$out"
    if [ -n "$(git status --porcelain)" ]; then
      git add -A
      git commit --quiet -m "chore: release $PACKAGE-v$(sed -n 's/^version=//p' "$out")"
    fi
  fi
  version="$(sed -n 's/^version=//p' "$out")"
  rm -f "$out"
  [ -n "$version" ] || fail "the version step gave no version"
  [ -z "$(git status --porcelain)" ] || fail "the version step left uncommitted changes"
  [ "$(git rev-list --count "$base..HEAD")" -le 1 ] || fail "the version step made several commits"

  # One run releases one crate. A dependent crate may only get the new version requirement.
  after="$(other_versions)"
  if [ "$before" != "$after" ]; then
    diff <(echo "$before") <(echo "$after") || true
    fail "the version step changed the version of other crates than $PACKAGE"
  fi
  others="$(git diff --name-only "$base" HEAD -- ':(glob)**/CHANGELOG.md' ":(exclude)$CHANGELOG")"
  [ -z "$others" ] || fail "the version step changed the changelog of other crates: $others"
}

prepare() {
  local attempt base head branch tag pr url run id status conclusion version=""
  # Found out now, not when the tag exists and nothing would publish it.
  [ "$(gh api "repos/$repo/actions/workflows/release.yml" --jq .state)" = active ] \
    || fail "release.yml is disabled: enable it first (gh workflow enable release.yml)"
  git config user.name "github-actions[bot]"
  git config user.email "41898282+github-actions[bot]@users.noreply.github.com"

  for attempt in $(seq "$max_attempts"); do
    git fetch --quiet --force --tags origin "$DEFAULT_BRANCH"
    git checkout --quiet -B "$DEFAULT_BRANCH" FETCH_HEAD
    base="$(git rev-parse HEAD)"
    echo "attempt $attempt on $DEFAULT_BRANCH $base"
    version_step "$base"
    tag="$PACKAGE-v$version"
    if git ls-remote --exit-code --tags origin "refs/tags/$tag" > /dev/null; then
      fail "$tag already exists. When its release is still a draft, run release.yml on the tag."
    fi
    head="$(git rev-parse HEAD)"
    output "version=$version" "tag=$tag" "base=$base" "head=$head"

    if [ "$head" = "$base" ]; then
      [ "$UNTAGGED_HEAD" = true ] || fail "$tag is on $DEFAULT_BRANCH without a tag and there is" \
        "nothing to commit. Run again with release-untagged-head to release it as it stands."
      run="$(newest_run "$base" 0)"
      read -r id status conclusion url <<< "$run"
      if [ -n "$id" ] && { [ "$status" != completed ] || [ "$conclusion" = success ]; }; then
        wait_ci "$base" 0
      else
        gh workflow run ci.yml -R "$repo" --ref "$DEFAULT_BRANCH"
        # The run tests the tip of the branch, which has to be the commit that gets the tag.
        [ "$(remote_head)" = "$base" ] || continue
        wait_ci "$base" "${id:-0}"
      fi
      output "mode=head"
      return
    fi

    # A new pull request on every attempt: a push to an open one starts no CI.
    branch="release/bump-$PACKAGE"
    for pr in $(gh pr list -R "$repo" --head "$branch" --state open --json number --jq '.[].number'); do
      gh pr close "$pr" -R "$repo"
    done
    push --force origin "HEAD:refs/heads/$branch"
    url="$(GH_TOKEN="$PUSH_TOKEN" gh pr create -R "$repo" --base "$DEFAULT_BRANCH" --head "$branch" \
      --title "$(git log -1 --format=%s)" --body "Version commit for \`$tag\`, opened by the
[Bump and release run]($GITHUB_SERVER_URL/$repo/actions/runs/$GITHUB_RUN_ID), which merges it once
ci.yml is green and then tags the commit that lands on \`$DEFAULT_BRANCH\`. Do not merge or push by hand.")"
    pr="${url##*/}"
    output "pr=$pr" "branch=$branch"
    echo "pull request #$pr ($branch) at $head"
    if [ "$PUSH_TOKEN" = "$GH_TOKEN" ]; then
      gh workflow run ci.yml -R "$repo" --ref "$branch"
    fi
    wait_ci "$head" 0
    if [ "$(remote_head)" = "$base" ]; then
      output "mode=pr"
      return
    fi
    echo "::notice::$DEFAULT_BRANCH moved during the checks; starting over"
  done
  fail "$DEFAULT_BRANCH kept moving during $max_attempts attempts; run bump again"
}

land() {
  local sha="" parents
  if [ "$MODE" = head ]; then
    output "sha=$HEAD"
    return
  fi
  # GITHUB_TOKEN cannot bypass the rules of main, so the required checks still decide.
  gh pr merge "$PR" -R "$repo" --rebase --match-head-commit "$HEAD"
  for _ in $(seq 30); do
    sha="$(gh pr view "$PR" -R "$repo" --json state,mergeCommit \
      --jq 'select(.state == "MERGED") | .mergeCommit.oid // ""')" || true
    [ -z "$sha" ] || break
    sleep "$((poll < 5 ? poll : 5))"
  done
  [ -n "$sha" ] || fail "pull request #$PR is not merged"
  output "sha=$sha"
  gh api -X DELETE "repos/$repo/git/refs/heads/$BRANCH" > /dev/null 2>&1 || true
  # The rebase gives the commit a new SHA; it has to carry what was tested, on the tested base.
  git fetch --quiet origin "$sha"
  parents="$(git show -s --format=%P "$sha")"
  if [ "$(git rev-parse "$sha^{tree}")" != "$(git rev-parse "$HEAD^{tree}")" ] || [ "$parents" != "$BASE" ]; then
    fail "$sha is not the tested $HEAD on $BASE, so it gets no tag. The version is on" \
      "$DEFAULT_BRANCH: run again with release-untagged-head."
  fi
  echo "pull request #$PR landed as $sha"
}

create_tag() {
  gh api "repos/$repo/git/refs" -f "ref=refs/tags/$TAG" -f "sha=$SHA" > /dev/null
}

tag() {
  local notes section args
  # GitHub answers 403 "Resource not accessible by integration" when GITHUB_TOKEN creates a ref to
  # a commit that changes a workflow file; a token with the workflows permission can.
  if ! create_tag && ! GH_TOKEN="$PUSH_TOKEN" create_tag; then
    fail "cannot create $TAG at $SHA. If that commit changes .github/workflows, merge any other" \
      "change to $DEFAULT_BRANCH and run again with release-untagged-head."
  fi
  echo "::notice title=bump::tagged $TAG at $SHA"

  notes="$(mktemp)"
  # Every GitHub release of this repository is a development snapshot, published as a prerelease.
  printf '> [!WARNING]\n> Dev build: a development snapshot, published as a prerelease.\n' > "$notes"
  args=(--verify-tag --draft --prerelease --title "$TAG (dev build)" --notes-file "$notes")
  git fetch --quiet origin "$SHA"
  # A crate without a changelog, or without a section for this version, gets GitHub's own notes.
  section="$(git show "$SHA:$CHANGELOG" 2> /dev/null | .github/scripts/changelog-section.sh "$VERSION")" || true
  if [ -n "$section" ]; then
    printf '\n%s\n' "$section" >> "$notes"
  else
    args+=(--generate-notes)
  fi
  gh release create "$TAG" -R "$repo" "${args[@]}"
  # A tag made with GITHUB_TOKEN starts no workflow.
  gh workflow run release.yml -R "$repo" --ref "$TAG" -f "tag=$TAG"
  echo "::notice title=bump::started release.yml for $TAG"
}

abandon() {
  gh pr close "$PR" -R "$repo" --comment "Closed by bump: no tag and no release."
  gh api -X DELETE "repos/$repo/git/refs/heads/$BRANCH" > /dev/null || true
}

case "${1:-}" in
  prepare | land | tag | abandon) "$1" ;;
  *) echo "usage: bump.sh prepare | land | tag | abandon" >&2; exit 2 ;;
esac
