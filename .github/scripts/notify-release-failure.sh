#!/usr/bin/env bash
# Opens a `release-failure` issue for a failed bump.yml or release.yml run, or comments on the open
# issue about the same release.
#
# usage: notify-release-failure.sh <what: a tag or a crate>
# NEEDS is `toJSON(needs)` of the calling job.
set -euo pipefail

what="$(tr -cd 'A-Za-z0-9._+-' <<< "${1:?usage: notify-release-failure.sh <tag or crate>}")"
repo="$GITHUB_REPOSITORY"
marker="<!-- release-failure ref=$what -->"
run="$GITHUB_SERVER_URL/$repo/actions/runs/$GITHUB_RUN_ID/attempts/$GITHUB_RUN_ATTEMPT"
jobs="$(jq -r '[to_entries[] | select(.value.result == "failure") | .key] | join(", ")' <<< "$NEEDS")"
# release.yml is started by bump.yml, so its actor may be a bot, which nobody reads.
mention=""
[[ "$GITHUB_TRIGGERING_ACTOR" == *"[bot]" ]] || mention="@$GITHUB_TRIGGERING_ACTOR "
body="$mention$GITHUB_WORKFLOW failed for \`$what\`.

- Run: $run
- Commit: $GITHUB_SERVER_URL/$repo/commit/$GITHUB_SHA
- Failed jobs: $jobs

$marker"

issue="$(gh issue list -R "$repo" --state open --label release-failure --limit 100 --json number,body \
  | jq -r --arg marker "$marker" '[.[] | select(.body | contains($marker)) | .number][0] // empty')"
if [ -n "$issue" ]; then
  gh issue comment "$issue" -R "$repo" --body "$body"
else
  gh issue create -R "$repo" --label release-failure --title "Release failed: $what" --body "$body"
fi
