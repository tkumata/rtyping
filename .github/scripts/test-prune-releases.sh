#!/usr/bin/env bash
set -euo pipefail

script_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
fixture_dir=$(mktemp -d)
trap 'rm -r -- "$fixture_dir"' EXIT

export PATH="$fixture_dir:$PATH"
export GITHUB_REPOSITORY=audit/example
export MOCK_PAGES="$fixture_dir/pages.json"
export MOCK_TRACE="$fixture_dir/deletions"
unset GH_TOKEN GITHUB_TOKEN

cat > "$fixture_dir/gh" <<'MOCK'
#!/usr/bin/env bash
set -euo pipefail

case "$*" in
  'api --paginate --slurp repos/audit/example/releases?per_page=100')
    if [[ "$MOCK_FAILURE" == list ]]; then
      exit 23
    fi
    cat "$MOCK_PAGES"
    ;;
  'api --method DELETE --silent repos/audit/example/releases/'*)
    printf '%s\n' "${5##*/}" >> "$MOCK_TRACE"
    if [[ "$MOCK_FAILURE" == delete ]]; then
      exit 24
    fi
    ;;
  *)
    printf 'Unexpected GitHub CLI arguments: %s\n' "$*" >&2
    exit 1
    ;;
esac
MOCK
chmod +x "$fixture_dir/gh"

check_case() {
  local description=$1 failure=$2 expected_status=$3 expected_deletions=$4
  local actual_status=0 actual_deletions
  : > "$MOCK_TRACE"
  MOCK_FAILURE=$failure bash "$script_dir/prune-releases.sh" || actual_status=$?
  actual_deletions=$(cat "$MOCK_TRACE")
  if [[ "$actual_status" != "$expected_status" || "$actual_deletions" != "$expected_deletions" ]]; then
    printf '%s: expected status %s and deleted IDs [%s], got status %s and [%s]\n' \
      "$description" "$expected_status" "$expected_deletions" "$actual_status" "$actual_deletions" >&2
    exit 1
  fi
}

jq -n '[[]]' > "$MOCK_PAGES"
check_case 'no releases' none 0 ''

jq -n '[[range(1; 11) | {id: ., draft: false, published_at: "2026-01-01"}]]' > "$MOCK_PAGES"
check_case 'ten releases' none 0 ''

jq -n '[[range(1; 12) | {id: ., draft: false, published_at: "2026-01-01"}]]' > "$MOCK_PAGES"
check_case 'eleven releases' none 0 '1'

jq -n '[
  [range(1; 9) | {id: ., draft: false, published_at: "2026-01-03"}],
  [
    (range(9; 12) | {id: ., draft: false, published_at: "2026-01-01"}),
    {id: 12, draft: false, prerelease: true, published_at: "2026-01-02"},
    {id: 13, draft: true, published_at: "2026-01-03"}
  ]
]' > "$MOCK_PAGES"
check_case 'multiple pages, publication order, ID ties, drafts, and prereleases' none 0 $'10\n9'
check_case 'listing fails before any deletion' list 23 ''
check_case 'deletion failure stops the loop' delete 24 '10'

printf 'Release retention checks passed.\n'
