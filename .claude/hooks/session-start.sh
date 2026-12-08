#!/usr/bin/env bash
# SessionStart hook: give Claude a short, factual snapshot of where work stands, and prepare
# cloud sessions (git hooks, STACK dependencies). Plain stdout becomes session context.
# Keep the output small (< 2 KB) and factual — no instructions.

# shellcheck source=lib.sh
. "$(dirname "$0")/lib.sh"

cd "$PROJECT_DIR" 2>/dev/null || exit 0
source_kind="$(json_get .source)"

lines=""
add() {
  lines="${lines}$1
"
}

# --- Cloud sessions: idempotent setup on fresh containers ----------------------------------
if [ "${CLAUDE_CODE_REMOTE:-}" = "true" ] && [ "$source_kind" = "startup" ] && [ -f scripts/setup ]; then
  log_file="${TMPDIR:-/tmp}/isupply-mail-setup.log"
  if bash scripts/setup --quiet >"$log_file" 2>&1; then
    add "- Cloud setup: scripts/setup completed (log: $log_file)."
  else
    add "- Cloud setup: scripts/setup reported problems (log: $log_file)."
  fi
fi

if [ "${CLAUDE_CODE_REMOTE:-}" = "true" ]; then
  add "- Cloud session: GitHub GraphQL is unavailable, so gh issue/pr/label-list subcommands fail; REST equivalents are in docs/agentic/github-cli.md."
fi

# --- Git position (all work lands on main, ADR-0005) ----------------------------------------
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  branch="$(git branch --show-current 2>/dev/null || true)"
  dirty="$(git status --porcelain 2>/dev/null | wc -l | tr -d ' ')"
  ahead_behind=""
  if git rev-parse --verify --quiet origin/main >/dev/null 2>&1 && [ -n "$branch" ]; then
    counts="$(git rev-list --left-right --count origin/main...HEAD 2>/dev/null || true)"
    [ -n "$counts" ] && ahead_behind=" | vs origin/main: $(printf '%s' "$counts" | awk '{print $2 " ahead, " $1 " behind"}')"
  fi
  add "- Branch: ${branch:-detached HEAD} | uncommitted files: ${dirty}${ahead_behind}"
fi

# --- Roadmap frontier (docs/wayfinder/v1/tickets/*.md frontmatter) ----------------------------
# Open tickets, and the first open AFK ticket (in file-name order) whose blocked-by are all closed.
tickets_dir="docs/wayfinder/v1/tickets"
set -- "$tickets_dir"/*.md
if [ -f "$1" ]; then
  frontier="$(LC_ALL=C awk '
    FNR == 1 {
      if (id != "") title[id] = t
      id = FILENAME; sub(/^.*\//, "", id); sub(/\.md$/, "", id)
      order[++n] = id; status[id] = ""; mode[id] = ""; blocked[id] = ""
      fm = 0; done_fm = 0; t = ""; in_list = 0
    }
    { sub(/\r$/, "") }
    done_fm { if (t == "" && $0 ~ /^# /) { t = substr($0, 3) } next }
    /^---[ \t]*$/ { if (fm) { done_fm = 1 } else if (FNR == 1) { fm = 1 } next }
    !fm { done_fm = 1; next }
    in_list && /^[ \t]*-[ \t]/ { v = $0; sub(/^[ \t]*-[ \t]*/, "", v); gsub(/[ \t"\047]/, "", v); if (v != "") blocked[id] = blocked[id] " " v; next }
    { in_list = 0 }
    /^status:/ { v = $0; sub(/^status:[ \t]*/, "", v); gsub(/[ \t]/, "", v); status[id] = tolower(v) }
    /^mode:/ { v = $0; sub(/^mode:[ \t]*/, "", v); gsub(/[ \t]/, "", v); mode[id] = tolower(v) }
    /^blocked-by:/ {
      v = $0; sub(/^blocked-by:[ \t]*/, "", v)
      if (v == "") { in_list = 1 }
      gsub(/[][\"\047]/, "", v); gsub(/,/, " ", v); blocked[id] = " " v
    }
    END {
      if (id != "") title[id] = t
      open = 0; next_id = ""
      for (i = 1; i <= n; i++) {
        k = order[i]
        if (status[k] != "open") continue
        open++
        if (next_id != "" || mode[k] != "afk") continue
        m = split(blocked[k], b, " "); ok = 1
        for (j = 1; j <= m; j++) if (b[j] != "" && status[b[j]] != "closed") { ok = 0; break }
        if (ok) next_id = k
      }
      if (next_id == "") printf "%d open tickets; no open AFK ticket is unblocked (the rest wait on HITL tickets or blockers)", open
      else printf "%d open tickets; next AFK ticket: %s (%s)", open, next_id, title[next_id]
    }' "$@" 2>/dev/null || true)"
  add "- Roadmap (${tickets_dir}): ${frontier:-could not be read}."
else
  add "- Roadmap: none (${tickets_dir}/ has no tickets)."
fi

# --- Application workspace (stack chosen in ADR-0002) ----------------------------------------
if [ -f Cargo.toml ]; then
  markers="$(grep -rl 'STACK:' scripts .claude/hooks 2>/dev/null | wc -l | tr -d ' ')"
  add "- Technology stack: ADR-0002; workspace exists (Cargo.toml)."
  [ "$markers" != "0" ] && add "- ${markers} file(s) still contain STACK: placeholders (the workspace bootstrap ticket wires them)."
else
  add "- Technology stack: ADR-0002; no application code yet (no Cargo.toml). The roadmap ticket \"Bootstrap the Rust, Tauri and React workspace\" creates it; until then scripts/check runs repo-level checks only."
fi

# --- Tooling warnings --------------------------------------------------------------------
command -v jq >/dev/null 2>&1 || add "- jq is not installed: hooks fall back to python (slower). scripts/doctor has install hints."
command -v gh >/dev/null 2>&1 || add "- gh (GitHub CLI) is not installed: CI runs on GitHub cannot be checked."

printf 'iSupply Mail session context:\n%s' "$lines"
exit 0
