---
name: handoff
description: Save the state of in-progress work so another session or agent can resume without re-discovery — write a handoff note (done, next steps, decisions, open questions, gotchas), commit WIP on main only when the gate is green, and print a ready-to-paste resume prompt. Use before stopping, when context is getting large, or when switching tasks.
---

# Hand off in-progress work

Uncommitted: !`git status --short 2>/dev/null | head -30 || true`

Work lives on `main` ([ADR-0005](../../../docs/decisions/0005-main-only-ticket-workflow.md)), so there is no branch to push. A note in the repo is what carries the state.

## Steps

1. **Find the note.** For roadmap work, use the ticket file in `docs/wayfinder/v1/tickets/`. For other work, use `docs/plans/<slug>.md` (create it from the template if missing).
2. **Add a dated "Progress log" entry:**
   - **Done**: what is finished and verified, with evidence (commands and results).
   - **In progress**: the exact state (for example "test X written and failing as expected; implementation not started").
   - **Next steps**: ordered and concrete, naming files and functions.
   - **Decisions made** and why. Anything worth an ADR becomes `/adr`.
   - **Open questions** for the owner, and blockers.
   - **Gotchas** the next agent would otherwise re-learn (consider `/codify-lesson`).
3. **Commit or leave uncommitted.** Run `scripts/check`. If it is green, commit the work and the note on `main` (`/commit`, type `wip` is fine). If it is red, do not commit broken code to `main`: leave the changes uncommitted and commit only the note if the note stands alone. Say which you did.
4. **Print a resume prompt:**

   ```
   Resume <ticket or task>. Read <note path>, progress log and next steps, then continue with step <k>:
   <short description>. Run scripts/check before committing.
   ```

   The SessionStart hook also surfaces open plan checkboxes.
