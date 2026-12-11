#!/usr/bin/env bash
set -euo pipefail

AGENT="${1:-codex}"

PROJECT_ROOT="$(git rev-parse --show-toplevel)"
cd "${PROJECT_ROOT}"

STATE_DIR=".agent-hooks/state"
STATE_FILE="${STATE_DIR}/pipeline_state"
LOG_DIR="${STATE_DIR}/logs"
REVIEW_INSTRUCTION="Rust のすべての検証に合格しました。作業を終了する前に、現在の未コミットの変更のうち、Rust 関連ファイル（*.rs、Cargo.toml、Cargo.lock、clippy.toml、.clippy.toml、build.rs、rust-toolchain、rust-toolchain.toml、.cargo/**）のみを対象として、コード品質、正確性、リグレッション、セキュリティ、テストカバレッジの観点でレビューしてください。Markdown ファイルを含む、対象範囲外の変更はレビューしないでください。指定された範囲内で、修正可能な指摘事項をすべて修正してください。Rust 関連ファイルを変更した場合は、すべての修正を完了し、Stop hook による再検証が完了してから、作業の完了を報告してください。指摘事項がない場合は、その旨を明示的に報告し、作業を終了してください。"
RUST_PATHS=(
  ':(glob)*.rs'
  ':(glob)**/*.rs'
  Cargo.toml
  Cargo.lock
  clippy.toml
  .clippy.toml
  build.rs
  rust-toolchain
  rust-toolchain.toml
  ':(glob).cargo/**'
)

mkdir -p "${LOG_DIR}"

PHASE="idle"
CHECK_FINGERPRINT=""
VALIDATED_FINGERPRINT=""

load_state() {
  [ -f "${STATE_FILE}" ] || return 0

  while IFS='=' read -r key value; do
    case "${key}" in
      phase) PHASE="${value}" ;;
      check_fingerprint) CHECK_FINGERPRINT="${value}" ;;
      validated_fingerprint) VALIDATED_FINGERPRINT="${value}" ;;
    esac
  done < "${STATE_FILE}"
}

save_state() {
  local temporary
  temporary="$(mktemp "${STATE_FILE}.XXXXXX")"
  {
    printf 'phase=%s\n' "${PHASE}"
    printf 'check_fingerprint=%s\n' "${CHECK_FINGERPRINT}"
    printf 'validated_fingerprint=%s\n' "${VALIDATED_FINGERPRINT}"
  } > "${temporary}"
  mv -f "${temporary}" "${STATE_FILE}"
}

has_rust_changes() {
  ! git diff --quiet HEAD -- "${RUST_PATHS[@]}" \
    || [ -n "$(git ls-files --others --exclude-standard -- "${RUST_PATHS[@]}")" ]
}

rust_fingerprint() {
  {
    git diff --binary HEAD -- "${RUST_PATHS[@]}"

    while IFS= read -r -d '' path; do
      printf 'untracked:%s\0' "${path}"
      git hash-object -- "${path}"
    done < <(git ls-files -z --others --exclude-standard -- "${RUST_PATHS[@]}" | sort -z)
  } | shasum -a 256 | awk '{print $1}'
}

run_and_log() {
  local name="$1"
  local cmd="$2"
  local log="${LOG_DIR}/${name}.log"
  local temporary
  local status=0
  temporary="$(mktemp "${STATE_DIR}/.${name}-log.XXXXXX")" || return 1

  {
    echo "\$ ${cmd}"
    echo
    bash -lc "${cmd}"
  } >"${temporary}" 2>&1 || status=$?
  mv -f "${temporary}" "${log}" || return 1
  return "${status}"
}

emit_continue() {
  local reason="$1"

  case "${AGENT}" in
    codex)
      jq -nc --arg reason "${reason}" \
        '{decision:"block", reason:$reason}'
      ;;
    copilot)
      jq -nc --arg reason "${reason}" \
        '{continue:false, message:$reason}'
      ;;
    *)
      jq -nc --arg reason "${reason}" \
        '{decision:"block", reason:$reason}'
      ;;
  esac
}

load_state

if ! has_rust_changes; then
  PHASE="idle"
  CHECK_FINGERPRINT=""
  save_state
  exit 0
fi

FINGERPRINT="$(rust_fingerprint)"

if [ "${FINGERPRINT}" = "${VALIDATED_FINGERPRINT}" ]; then
  PHASE="done"
  CHECK_FINGERPRINT=""
  save_state
  exit 0
fi

if [ "${PHASE}" = "build_pending" ] && [ "${FINGERPRINT}" != "${CHECK_FINGERPRINT}" ]; then
  PHASE="check_pending"
  CHECK_FINGERPRINT=""
fi

if [ "${PHASE}" != "build_pending" ]; then
  if run_and_log "check" "make check"; then
    PHASE="build_pending"
    CHECK_FINGERPRINT="${FINGERPRINT}"
    save_state
    emit_continue "make check に合格しました。Rust 関連の変更に追加の変更がない場合は、次に make build を実行してください。"
  else
    PHASE="check_pending"
    CHECK_FINGERPRINT=""
    save_state
    emit_continue "make check に失敗しました。根本原因を修正し、.agent-hooks/state/logs/check.log の内容を確認してください。"
  fi
  exit 0
fi

if run_and_log "build" "make build"; then
  if [ "$(rust_fingerprint)" = "${CHECK_FINGERPRINT}" ]; then
    PHASE="done"
    VALIDATED_FINGERPRINT="${CHECK_FINGERPRINT}"
    CHECK_FINGERPRINT=""
    save_state
    emit_continue "${REVIEW_INSTRUCTION}"
  else
    PHASE="check_pending"
    CHECK_FINGERPRINT=""
    save_state
    emit_continue "ビルド中に Rust 関連の変更内容が変わりました。make check を再実行してください。"
  fi
else
  PHASE="build_pending"
  save_state
  emit_continue "make build に失敗しました。根本原因を修正し、.agent-hooks/state/logs/build.log の内容を確認してください。"
fi
