#!/usr/bin/env bash
set -eo pipefail

releases_endpoint="repos/${GITHUB_REPOSITORY}/releases"
release_ids=$(gh api --paginate --slurp "${releases_endpoint}?per_page=100" |
  jq -r '[.[][] | select(.draft == false)] | sort_by(.published_at, .id) | reverse | .[10:][] | .id')

if [[ -z "$release_ids" ]]; then
  exit 0
fi

while IFS= read -r release_id; do
  gh api --method DELETE --silent "${releases_endpoint}/${release_id}"
done <<< "$release_ids"
