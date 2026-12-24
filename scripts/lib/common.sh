#!/usr/bin/env bash
# shellcheck shell=bash
# Shared helpers for scripts/*. Source this file; do not execute it.
#
# Portability contract (developers use macOS, Linux and Windows/Git Bash):
#   - bash 3.2 compatible: no associative arrays, no mapfile/readarray, no ${var,,}, no `|&`
#   - POSIX tools only (no GNU-only flags such as `sed -i` without suffix, `readlink -f`, `timeout`)
#   - repo tooling is Python 3.9+ standard library only

set -o errexit -o nounset -o pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
export REPO_ROOT

# rustup and user-level npm installs live here; hooks and workboy often start with a bare PATH.
for _d in "${HOME:-}/.local/bin" "${HOME:-}/.cargo/bin"; do
  if [ -d "$_d" ]; then
    case ":$PATH:" in
      *":$_d:"*) ;;
      *) PATH="$_d:$PATH" ;;
    esac
  fi
done
unset _d
export PATH

if [ -t 2 ] && [ -z "${NO_COLOR:-}" ]; then
  _c_red=$'\033[31m' _c_green=$'\033[32m' _c_yellow=$'\033[33m' _c_blue=$'\033[34m' _c_dim=$'\033[2m' _c_off=$'\033[0m'
else
  _c_red='' _c_green='' _c_yellow='' _c_blue='' _c_dim='' _c_off=''
fi

log() { printf '%s\n' "$*" >&2; }
log_step() { printf '%s==>%s %s\n' "$_c_blue" "$_c_off" "$*" >&2; }
log_ok() { printf '%s[ok]%s %s\n' "$_c_green" "$_c_off" "$*" >&2; }
log_warn() { printf '%s[warn]%s %s\n' "$_c_yellow" "$_c_off" "$*" >&2; }
log_err() { printf '%s[fail]%s %s\n' "$_c_red" "$_c_off" "$*" >&2; }
log_skip() { printf '%s[skip]%s %s\n' "$_c_dim" "$_c_off" "$*" >&2; }
die() {
  log_err "$*"
  exit 1
}
have() { command -v "$1" >/dev/null 2>&1; }

# Inside a git hook, git exports GIT_DIR, GIT_INDEX_FILE and similar variables. A test that runs git
# in a scratch folder would inherit them and act on this repository instead (a `git init` once turned
# the real checkout into a bare repository). Clear them before running any test suite.
clear_git_hook_env() {
  local v
  for v in $(git rev-parse --local-env-vars 2>/dev/null || true); do
    unset "$v"
  done
}

# Print the usage block at the top of the calling script (lines starting with "# " after the shebang).
usage() {
  sed -n '2,/^[^#]/{/^#/s/^# \{0,1\}//p;}' "$0" >&2
}

# Python 3.9+ interpreter for repo tooling. Windows installs often only provide `python`.
python_bin() {
  if [ -n "${PYTHON:-}" ]; then
    printf '%s' "$PYTHON"
    return 0
  fi
  local c
  for c in python3 python; do
    if have "$c" && "$c" -c 'import sys; sys.exit(0 if sys.version_info >= (3, 9) else 1)' >/dev/null 2>&1; then
      printf '%s' "$c"
      return 0
    fi
  done
  return 1
}

require_python() {
  PY="$(python_bin)" || die "Python 3.9+ is required for repo tooling. Run scripts/doctor for install hints."
  export PY
}

# --- Application workspace (stack chosen in ADR-0002) ------------------------
BOOTSTRAP_TICKET='the roadmap ticket "Bootstrap the Rust, Tauri and React workspace" (docs/wayfinder/v1/tickets/01-bootstrap-workspace.md)'

# The app is wired once the repo-root Cargo workspace exists (created by the bootstrap ticket).
stack_ready() { [ -f "$REPO_ROOT/Cargo.toml" ]; }

no_stack_note() {
  log_skip "$1 — no application workspace yet (no Cargo.toml at the repo root; $BOOTSTRAP_TICKET wires it)."
}

# Toolchain guards. They return 1 (not exit) so a step can report the failure.
need_cargo() {
  have cargo && return 0
  log_err "cargo not found. Run scripts/doctor for the install command."
  return 1
}

need_pnpm() {
  have pnpm && have node && return 0
  log_err "node and pnpm are required. Run scripts/doctor for the install commands."
  return 1
}

# Install JS dependencies when absent or older than the lockfile (a fresh git worktree has none).
ensure_js_deps() {
  need_pnpm || return 1
  local stamp="$REPO_ROOT/node_modules/.modules.yaml"
  if [ -f "$stamp" ] && [ ! "$REPO_ROOT/pnpm-lock.yaml" -nt "$stamp" ]; then
    return 0
  fi
  log_step "installing JS dependencies"
  (cd "$REPO_ROOT" && CI="${CI:-true}" pnpm install --frozen-lockfile --prefer-offline) || return 1
  # pnpm leaves the stamp untouched when nothing changed.
  if [ -f "$stamp" ]; then touch "$stamp"; fi
}

# The toolchain version pinned in rust-toolchain.toml.
rust_channel() {
  sed -n 's/^channel *= *"\(.*\)".*/\1/p' "$REPO_ROOT/rust-toolchain.toml"
}

# --- Git helpers -------------------------------------------------------------

# Merge-base with origin/main (falls back to main, then HEAD) — the reference for "changed files".
base_ref() {
  local b
  for b in origin/main main; do
    if git -C "$REPO_ROOT" rev-parse --verify --quiet "$b" >/dev/null 2>&1; then
      if git -C "$REPO_ROOT" merge-base HEAD "$b" 2>/dev/null; then
        return 0
      fi
    fi
  done
  printf 'HEAD'
}

# Repo-relative files changed vs base: committed, staged, unstaged and untracked. One per line.
changed_files() {
  local base
  base="$(base_ref)"
  {
    git -C "$REPO_ROOT" diff --name-only --diff-filter=ACMR "$base" -- 2>/dev/null || true
    git -C "$REPO_ROOT" ls-files --others --exclude-standard 2>/dev/null || true
  } | sort -u
}

# True when a changed file (deletions included) matches the given kind: rust | js.
app_changed() {
  local kind="$1" f base
  base="$(base_ref)"
  while IFS= read -r f; do
    case "$kind:$f" in
      rust:*.rs | rust:Cargo.toml | rust:*/Cargo.toml | rust:Cargo.lock | rust:rust-toolchain.toml | rust:*clippy.toml | \
        rust:*rustfmt.toml | rust:.cargo/* | rust:apps/desktop/src-tauri/*) return 0 ;;
      js:apps/desktop/src-tauri/*) ;;
      js:*.ts | js:*.tsx | js:*.js | js:*.jsx | js:*.mjs | js:*.cjs | js:apps/*.json | js:apps/*.css | js:apps/*.html | \
        js:package.json | js:pnpm-lock.yaml | js:pnpm-workspace.yaml | js:.nvmrc) return 0 ;;
    esac
  done < <(
    git -C "$REPO_ROOT" diff --name-only "$base" -- 2>/dev/null || true
    git -C "$REPO_ROOT" ls-files --others --exclude-standard 2>/dev/null || true
  )
  return 1
}

# --- Step runner ---------------------------------------------------------------
# Step functions run inside `if`, where bash disables errexit. A step must therefore
# collect its own status explicitly (rc=0; cmd || rc=1; return "$rc").
FAILED_STEPS=""

run_step() {
  local name="$1"
  shift
  log_step "$name"
  if "$@"; then
    log_ok "$name"
  else
    log_err "$name"
    # On GitHub Actions, an error annotation puts the failed step's name on the run summary.
    if [ "${GITHUB_ACTIONS:-}" = true ]; then
      printf '::error title=Step failed::%s failed (see the log above)\n' "$name" >&2
    fi
    FAILED_STEPS="${FAILED_STEPS}${FAILED_STEPS:+, }${name}"
  fi
}

finish_steps() {
  if [ -n "$FAILED_STEPS" ]; then
    log_err "Failed: $FAILED_STEPS"
    return 1
  fi
  log_ok "All steps passed"
}
