#!/usr/bin/env bash
# Prints the newest-listed commit of $REPO that contains commit $COMMIT and has been deployed to GitHub Pages, or nothing if there is none.
#
# GitHub creates a deployment as soon as its job is queued, and marks it successful even if the job then skipped its deploy step. Only a deployment that has the URL of the site was really made. A deployed commit keeps that status after a later deployment replaces it.
set -euo pipefail
: "${REPO:?}" "${COMMIT:?}"

deployments=$(gh api "repos/$REPO/deployments?environment=github-pages&per_page=30" --jq '.[] | "\(.id) \(.sha)"')
while read -r id commit; do
  [ -n "$id" ] || continue
  [ "$(gh api "repos/$REPO/compare/$COMMIT...$commit" --jq .status)" = ahead ] || continue
  made=$(gh api "repos/$REPO/deployments/$id/statuses" --jq '[.[] | select(.state == "success" and .environment_url != "")] | length')
  if [ "$made" -gt 0 ]; then
    echo "$commit"
    exit 0
  fi
done <<< "$deployments"
