#!/usr/bin/env bash
# Queues again the jobs of attempt $ATTEMPT of run $RUN_ID of $REPO that no runner took.
#
# With $TAG set, the run is the $TRY-th that builds the assets of that release, and this starts the next one, which builds only what the release still lacks. It does so even if other jobs failed too, since the release stays unpublished until it is complete. A release that is published and no longer the newest is left alone.
#
# Otherwise the run is of CI, and its failed jobs are run again, but only when nothing else failed in it, since it could not pass. A run of a pull request must also be the newest of its branch. Checks from an older main push can be left alone once a newer main push has passed them all.
set -euo pipefail
: "${REPO:?}" "${RUN_ID:?}" "${ATTEMPT:?}"

# Bounds the loop. GitHub keeps a job queued for between minutes and hours before it gives up on it.
readonly MAX_ATTEMPTS=20

jobs=$(gh api --paginate "repos/$REPO/actions/runs/$RUN_ID/attempts/$ATTEMPT/jobs?per_page=100" --jq '.jobs[] | select(.conclusion == "failure" or .conclusion == "cancelled") | [.id, .name] | @tsv')
unplaced=0
other=0
unplaced_names=()
while IFS=$'\t' read -r job name; do
  [ -n "$job" ] || continue
  annotations=$(gh api "repos/$REPO/check-runs/$job/annotations" --jq '[.[] | select(.message | contains("was not acquired by Runner"))] | length')
  if [ "$annotations" -gt 0 ]; then
    unplaced=$((unplaced + 1))
    unplaced_names+=("$name")
  else
    other=$((other + 1))
  fi
done <<<"$jobs"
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
run=$(gh api "repos/$REPO/actions/runs/$RUN_ID" --jq '[.workflow_id, .head_branch, .event, .head_sha, .created_at] | @tsv')
IFS=$'\t' read -r workflow branch event commit created <<<"$run"

superseding_run() {
  local name needed candidates candidate sha passed missing relation
  local LC_ALL=C
  export LC_ALL

  # Release and Pages jobs (including their prerequisites) can have work specific to this run.
  for name in "${unplaced_names[@]}"; do
    case "$name" in
      'Release'|"Start the release's asset builds"|'Check ('*|'Test ('*|'Composite scaled scenario'|\
      'Detect changed paths'|'PWA build'|'Deploy to GitHub Pages') return 1 ;;
    esac
  done

  needed=$(printf '%s\n' "${unplaced_names[@]}" | sort -u)
  candidates=$(gh api --paginate -X GET "repos/$REPO/actions/workflows/$workflow/runs" \
    -f branch=main -f event=push -f created=">$created" -F per_page=100 \
    --jq '.workflow_runs[] | [.id, .head_sha] | @tsv') || return 2

  while IFS=$'\t' read -r candidate sha; do
    [ -n "$candidate" ] && [ "$sha" != "$commit" ] || continue
    passed=$(gh api --paginate "repos/$REPO/actions/runs/$candidate/jobs?per_page=100" \
      --jq '.jobs[] | select(.conclusion == "success") | .name') || return 2
    missing=$(comm -23 - <(sort -u <<<"$passed") <<<"$needed") || return 2
    [ -z "$missing" ] || continue
    relation=$(gh api "repos/$REPO/compare/$commit...$sha?per_page=1" --jq .status) || return 2
    [ "$relation" = ahead ] || continue
    echo "$candidate"
    return 0
  done <<<"$candidates"
  return 1
}

# The runs of a pull request share a concurrency group, where running a superseded one again would cancel the newer. Each run of main has its own.
if [ "$branch" != main ]; then
  latest=$(gh api -X GET "repos/$REPO/actions/workflows/$workflow/runs" -f branch="$branch" -F per_page=1 --jq '.workflow_runs[0].id')
  if [ "$latest" != "$RUN_ID" ]; then
    echo "A newer run exists for $branch; leaving this one alone."
    exit 0
  fi
elif [ "$event" = push ]; then
  if replacement=$(superseding_run); then
    echo "Main run $replacement passed every unplaced check of run $RUN_ID; leaving this one alone."
    exit 0
  elif [ "$?" -eq 2 ]; then
    echo "::warning::Could not verify newer main checks; using the normal retry policy."
  fi
fi
if [ "$ATTEMPT" -ge "$MAX_ATTEMPTS" ]; then
  echo "::error::Run $RUN_ID still had unplaced jobs after $ATTEMPT attempts."
  exit 1
fi
gh api -X POST "repos/$REPO/actions/runs/$RUN_ID/rerun-failed-jobs"
echo "Re-ran the unplaced jobs of run $RUN_ID (attempt $ATTEMPT)."
