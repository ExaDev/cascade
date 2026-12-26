#!/usr/bin/env bash
# Queues again the jobs of attempt $ATTEMPT of run $RUN_ID of $REPO that no runner took.
#
# With $TAG set, the run is the $TRY-th that builds the assets of that release, and this starts the next one, which builds only what the release still lacks. It does so even if other jobs failed too, since the release stays unpublished until it is complete. A release that is published and no longer the newest is left alone.
#
# Otherwise the run is of CI, and its failed jobs are run again, but only when nothing else failed in it, since it could not pass. A run of a pull request must also be the newest of its branch.
set -euo pipefail
: "${REPO:?}" "${RUN_ID:?}" "${ATTEMPT:?}"

# Bounds the loop. GitHub keeps a job queued for between minutes and hours before it gives up on it.
readonly MAX_ATTEMPTS=20

jobs=$(gh api --paginate "repos/$REPO/actions/runs/$RUN_ID/attempts/$ATTEMPT/jobs" --jq '.jobs[] | select(.conclusion == "failure" or .conclusion == "cancelled") | .id')
unplaced=0
other=0
for job in $jobs; do
  annotations=$(gh api "repos/$REPO/check-runs/$job/annotations" --jq '[.[] | select(.message | contains("was not acquired by Runner"))] | length')
  if [ "$annotations" -gt 0 ]; then
    unplaced=$((unplaced + 1))
  else
    other=$((other + 1))
  fi
done
if [ "$unplaced" -eq 0 ]; then
  echo "No job was left without a runner."
  exit 0
fi

if [ -n "${TAG:-}" ]; then
  # A release is published once it holds every file. All that may still be left then is installing it through Homebrew, Scoop and the like, which install the newest release, so for an older one those jobs could only fail.
  latest=$(gh api "repos/$REPO/releases/latest" --jq .tag_name)
  published=$(gh api "repos/$REPO/releases?per_page=100" --jq '.[] | select(.draft | not) | .tag_name')
  if [ "$TAG" != "$latest" ] && grep -qxF "$TAG" <<<"$published"; then
    echo "$TAG is published and $latest is newer; leaving this run alone."
    exit 0
  fi
  if [ "${TRY:?}" -ge "$MAX_ATTEMPTS" ]; then
    echo "::error::The asset builds of $TAG still had unplaced jobs after $TRY runs."
    exit 1
  fi
  gh workflow run release-assets.yml --repo "$REPO" --ref "${REF:?}" -f tag="$TAG" -f try="$((TRY + 1))"
  echo "Started run $((TRY + 1)) of the asset builds of $TAG."
  exit 0
fi

if [ "$other" -gt 0 ]; then
  echo "$other jobs failed for another reason; leaving the run alone."
  exit 0
fi
read -r workflow branch < <(gh api "repos/$REPO/actions/runs/$RUN_ID" --jq '"\(.workflow_id) \(.head_branch)"')
# The runs of a pull request share a concurrency group, where running a superseded one again would cancel the newer. Each run of main has its own.
if [ "$branch" != main ]; then
  latest=$(gh api -X GET "repos/$REPO/actions/workflows/$workflow/runs" -f branch="$branch" -F per_page=1 --jq '.workflow_runs[0].id')
  if [ "$latest" != "$RUN_ID" ]; then
    echo "A newer run exists for $branch; leaving this one alone."
    exit 0
  fi
fi
if [ "$ATTEMPT" -ge "$MAX_ATTEMPTS" ]; then
  echo "::error::Run $RUN_ID still had unplaced jobs after $ATTEMPT attempts."
  exit 1
fi
gh api -X POST "repos/$REPO/actions/runs/$RUN_ID/rerun-failed-jobs"
echo "Re-ran the unplaced jobs of run $RUN_ID (attempt $ATTEMPT)."
