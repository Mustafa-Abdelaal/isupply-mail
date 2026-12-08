#!/usr/bin/env bash
# PreToolUse(Bash) guard. Denies (or escalates to a human) shell commands that are destructive,
# bypass the quality gate, rewrite protected history, or leak secrets. Reasons are written so
# Claude can choose a safe alternative.
#
# Covered: every force push (including --force-with-lease), --no-verify, core.hooksPath changes,
# catastrophic rm, curl|sh, environment/secret dumping, unrestricted nested agents; "ask" for
# work-destroying git. Pushing main is normal: all work lands on main (ADR-0005).
# While workboy runs (WORKBOY_RUN set), every "ask" becomes a "deny" (see pretool_decision in lib.sh).
# Extend with care and add a case to scripts/tests/test_hooks.py for every new rule.

# shellcheck source=lib.sh
. "$(dirname "$0")/lib.sh"

cmd="$(json_get .tool_input.command)"
[ -z "$cmd" ] && exit 0
GUARD_SUBJECT="$cmd"

# 1) Drop heredoc bodies (commit messages etc. are data, not commands).
nodoc="$(printf '%s\n' "$cmd" | awk '
  in_doc { if ($0 ~ "^[ \t]*" delim "[ \t]*$") in_doc = 0; next }
  {
    line = $0
    if (match(line, /<<-?[ \t]*["'"'"']?[A-Za-z_][A-Za-z0-9_]*["'"'"']?/)) {
      d = substr(line, RSTART, RLENGTH); gsub(/<<-?[ \t]*|["'"'"']/, "", d); delim = d; in_doc = 1
    }
    print line
  }')"

# 2) Remove quoted strings for structural checks (flags inside messages must not trigger rules).
unquoted="$(printf '%s' "$nodoc" | sed -e "s/'[^']*'//g" -e 's/"[^"]*"//g' | tr '\n\t' '  ' | tr -s ' ')"

# 3) Split into simple commands on ; && || | and newlines.
segments="$(printf '%s\n' "$unquoted" | awk '{ gsub(/&&|\|\||;|\|/, "\n"); print }')"

matches() { printf '%s' "$1" | grep -Eq -- "$2"; }

while IFS= read -r seg; do
  seg="$(printf '%s' "$seg" | sed -e 's/^ *//' -e 's/ *$//')"
  [ -z "$seg" ] && continue
  # strip leading env assignments and sudo
  core="$(printf '%s' "$seg" | sed -E 's/^(sudo +)?([A-Za-z_][A-Za-z0-9_]*=[^ ]* +)*//')"

  # --- git push ---------------------------------------------------------------
  if matches "$core" '^git( +-[Cc] +[^ ]+)* +push( |$)'; then
    if matches "$core" ' --no-verify( |$)'; then
      pretool_decision deny "Bypassing git hooks with --no-verify is not allowed. Fix the failing hook/check instead (run scripts/check)."
    fi
    if matches "$core" ' --mirror( |$)'; then
      pretool_decision deny "git push --mirror can overwrite every remote ref. Push main normally instead: git push origin main."
    fi
    if matches "$core" ' (--force|-f)( |$)| --force-with-lease| --force-if-includes| -[a-zA-Z]*f[a-zA-Z]*( |$)| \+[^ ]+'; then
      pretool_decision deny "Force-pushing (including --force-with-lease and +refspec) rewrites shared history on main and is never allowed. If the push is rejected, fetch and rebase onto origin/main, then push normally. If history really must be rewritten, stop and report it to the owner."
    fi
    if matches "$core" ' --delete( |$)| -d( |$)| :[^ ]+$'; then
      pretool_decision ask "This deletes a remote branch or tag. Confirm it is yours and no longer needed."
    fi
  fi

  # --- git commit --no-verify ----------------------------------------------------
  if matches "$core" '^git( +-[Cc] +[^ ]+)* +commit( |$)' &&
    matches "$core" ' --no-verify( |$)| -[a-zA-Z]*n[a-zA-Z]*( |$)'; then
    pretool_decision deny "Bypassing git hooks (--no-verify / -n) is not allowed. Fix what the pre-commit hook reports."
  fi

  # --- core.hooksPath: the git hooks are the commit gate ------------------------------------
  if matches "$core" '^git .*-c *core\.hooksPath' ||
    matches "$core" '^git( +-[Cc] +[^ ]+)* +config .*--unset(-all)? +core\.hooksPath'; then
    pretool_decision deny "Overriding or unsetting core.hooksPath disables the git hooks (secret scan, commit report check). It must stay .githooks."
  fi
  if matches "$core" '^git( +-[Cc] +[^ ]+)* +config( +-[^ ]+)* +core\.hooksPath +[^ ]'; then
    hp="$(printf '%s' "$core" | sed -E 's/.* core\.hooksPath +([^ ]+).*/\1/')"
    hp="${hp#./}"
    hp="${hp%/}"
    case "$hp" in
      .githooks | [0-9]*'>'* | '>'*) ;;
      *) pretool_decision deny "core.hooksPath must stay .githooks: pointing it elsewhere disables the git hooks (secret scan, commit report check)." ;;
    esac
  fi

  # --- work-destroying git: human confirms ----------------------------------------
  if matches "$core" '^git( +-[Cc] +[^ ]+)* +(reset +.*--hard|clean +.*-[a-zA-Z]*f|checkout +(--? +)?\.( |$)|restore +(--worktree +)?\.( |$)|stash +(drop|clear)|branch +.*-D|filter-branch|filter-repo|reflog +expire|update-ref +-d)'; then
    pretool_decision ask "This git command irreversibly discards work (uncommitted changes, stashes, branches or history). Confirm nothing valuable is lost — consider 'git stash' or a backup branch first."
  fi

  # --- GitHub: destructive or outward-facing -----------------------------------------
  if matches "$core" '^gh +repo +delete( |$)'; then
    pretool_decision deny "Deleting repositories is never done by agents."
  fi
  if matches "$core" '^gh +secret +'; then
    pretool_decision deny "Agents never read or write repository secrets. Ask the user to manage secrets in GitHub settings."
  fi
  if matches "$core" '^gh +api +.*(-X|--method) *(DELETE|PUT)( |$)'; then
    pretool_decision ask "This GitHub API call modifies or deletes repository state. Confirm it is intended."
  fi

  # --- environment dumps --------------------------------------------------------------
  if matches "$core" '^(printenv|env|export -p|set)$'; then
    pretool_decision deny "Dumping the whole environment can leak tokens (GH_TOKEN, API keys) into the transcript. Read the specific non-secret variable you need instead."
  fi
  if matches "$core" '^printenv +[A-Za-z0-9_]*(TOKEN|SECRET|PASSWORD|PASSWD|API_KEY|APIKEY|PRIVATE_KEY|ACCESS_KEY)'; then
    pretool_decision deny "Printing a secret-bearing variable would leak it into the transcript. Check presence instead, e.g. [ -n \"\$VAR\" ] && echo set."
  fi

  # --- unrestricted nested agents -----------------------------------------------------
  if matches "$core" '^claude .*(--dangerously-skip-permissions|bypassPermissions)'; then
    pretool_decision deny "Starting a nested Claude with permissions bypassed is not allowed from inside a session."
  fi
done <<EOF
$segments
EOF

# --- catastrophic rm (quote characters removed but their contents kept: rm -rf "$HOME") ------
dequoted_segments="$(printf '%s\n' "$nodoc" | tr -d "\"'" | tr '\t' ' ' | awk '{ gsub(/&&|\|\||;|\|/, "\n"); print }')"
while IFS= read -r seg; do
  core="$(printf '%s' "$seg" | sed -E -e 's/^ +//' -e 's/^(sudo +)?([A-Za-z_][A-Za-z0-9_]*=[^ ]* +)*//')"
  if matches "$core" '^rm +(-[a-zA-Z-]+ +)*-[a-zA-Z]*[rR]' &&
    matches "$core" ' (/\*?|~/?|\$\{?HOME\}?/?|\.{1,2}/?|\*|\.git/?)( |$)'; then
    pretool_decision deny "Refusing recursive delete of a root, home, repository or .git path. Delete specific build/output directories by name instead."
  fi
done <<EOF
$dequoted_segments
EOF

# --- whole-command checks (need pipes / quotes intact) -------------------------------------
if matches "$nodoc" '(curl|wget)[^|]*\|[ ]*(sudo[ ]+)?(ba|z|da|k)?sh( |$)'; then
  pretool_decision deny "Piping a remote script into a shell is blocked (supply-chain risk). Download it, show the user what it does, and let them run it."
fi
if matches "$nodoc" '(echo|printf|print)[^;&|]*\$\{?[A-Za-z0-9_]*(TOKEN|SECRET|PASSWORD|PASSWD|API_KEY|APIKEY|PRIVATE_KEY|ACCESS_KEY)[A-Za-z0-9_]*'; then
  pretool_decision deny "Printing a secret-bearing variable would leak it into the transcript. Check presence instead, e.g. [ -n \"\$VAR\" ] && echo set."
fi

exit 0
