#!/usr/bin/env bash
# Re-runs the failed jobs of run $RUN_ID (attempt $ATTEMPT) of $REPO when every one of them failed only because no runner took it.
set -euo pipefail
: "${REPO:?}" "${RUN_ID:?}" "${ATTEMPT:?}"

# Bounds the loop. GitHub waits about a quarter of an hour before giving up on a job, so this spans several hours of shortage.
readonly MAX_ATTEMPTS=20

jobs=$(gh api --paginate "repos/$REPO/actions/runs/$RUN_ID/attempts/$ATTEMPT/jobs" --jq '.jobs[] | select(.conclusion == "failure" or .conclusion == "cancelled") | .id')
if [ -z "$jobs" ]; then
  echo "No failed jobs."
  exit 0
fi
for job in $jobs; do
  unplaced=$(gh api "repos/$REPO/check-runs/$job/annotations" --jq '[.[] | select(.message | contains("was not acquired by Runner"))] | length')
  if [ "$unplaced" -eq 0 ]; then
    echo "Job $job failed for another reason; leaving the run alone."
    exit 0
  fi
done

# Re-running a superseded run would join its concurrency group and cancel or displace the newer one.
read -r workflow branch < <(gh api "repos/$REPO/actions/runs/$RUN_ID" --jq '"\(.workflow_id) \(.head_branch)"')
latest=$(gh api -X GET "repos/$REPO/actions/workflows/$workflow/runs" -f branch="$branch" -F per_page=1 --jq '.workflow_runs[0].id')
if [ "$latest" != "$RUN_ID" ]; then
  echo "A newer run exists for $branch; leaving this one alone."
  exit 0
fi

if [ "$ATTEMPT" -ge "$MAX_ATTEMPTS" ]; then
  echo "::error::Run $RUN_ID still had unplaced jobs after $ATTEMPT attempts."
  exit 1
fi
gh api -X POST "repos/$REPO/actions/runs/$RUN_ID/rerun-failed-jobs"
echo "Re-ran the unplaced jobs of run $RUN_ID (attempt $ATTEMPT)."
