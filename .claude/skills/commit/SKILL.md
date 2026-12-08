---
name: commit
description: Create well-scoped Conventional Commits on main from the current changes — review the diff, split unrelated changes, write a type(scope) summary plus a body with the Verification, Decisions and Docs lines, let the git hooks run, commit. Use when asked to commit.
argument-hint: "[optional message hint]"
allowed-tools: Bash(git status:*), Bash(git diff:*), Bash(git add:*), Bash(git commit:*), Bash(git log:*)
---

# Commit

Status:
!`git status --short 2>/dev/null | head -40 || true`
Recent commits:
!`git log --oneline -8 2>/dev/null || true`

## Steps

1. **Read the full diff** (`git diff` and `git diff --staged`). Look for debug output, commented-out
   code, secrets, real email data and unrelated edits. Remove them or ask about them.
2. **Split** unrelated changes into separate commits (`git add <paths>` per group). Each commit should
   build and pass tests on its own.
3. **Write the message** in Conventional Commits form:

   ```
   <type>(<scope>): <imperative summary, ≤ 72 chars, no period>

   <why: the problem and the reasoning; what alternatives were rejected, wrapped at 72>

   Verification: <the commands you ran and their result, for example "scripts/check green; 14 tests added">
   Decisions: <each choice you made that the owner might not expect, or "none">
   Docs: <the docs you updated, or "none needed">
   ```

   The commit-msg hook rejects a body without the three report lines. For roadmap work, name the
   ticket in the summary or body (for example `Ticket: 12-local-store`).

   - **type**: feat, fix, refactor, perf, test, docs, build, ci, chore, revert. Breaking changes get
     `!` after the type/scope and a `BREAKING CHANGE:` footer.
   - **scope**: one of sync, imap, smtp, mime, render, compose, threading, search, auth, storage,
     notify, ui, l10n, web, desktop, mobile, server, fixtures, tooling, agent, ci, docs, deps.
   - If a session attribution trailer is required by your environment, append it after the refs.
4. **Commit** with `git commit -F <file>` or a heredoc. Never pass `--no-verify`. If the pre-commit hook
   fails (secret scan, gate), fix the cause and commit again.
5. **Confirm** with `git log --oneline -3` and report the commit(s). Everything lands on `main`; do not create branches or
   pull requests ([ADR-0005](../../../docs/decisions/0005-main-only-ticket-workflow.md)).
