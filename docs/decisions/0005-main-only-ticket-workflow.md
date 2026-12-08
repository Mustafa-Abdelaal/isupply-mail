# ADR-0005: Work on `main` from a ticket roadmap, built unattended and tests first

- **Status:** Accepted (2026-12-08)
- **Date:** 2026-12-08
- **Deciders:** project owner
- **Related:** [ADR-0003](0003-agent-first-repository-conventions.md) (this ADR amends its branch, issue and PR conventions) · [roadmap](../wayfinder/v1/map.md) · [testing strategy](../testing/strategy.md)

## Context

This is a solo project, built mostly by agents while the owner is away. ADR-0003 assumed GitHub issues,
one branch per issue and pull requests. That adds waiting and ceremony with only one human to review.
The owner already runs api-workspace hands-off: a roadmap written ahead, agents working through it,
and commits straight to `main`. The owner's runner for that is workboy (`~/.claude/tools/workboy`).

The risk of unattended agents is tests that only agree with whatever was built.

## Decision

1. **Everything lands on `main`.** There are no feature branches, issues or pull requests. workboy
   builds each ticket in its own temporary worktree and lands it as one squashed commit on `main`.
   Force-push and skipping git hooks stay forbidden.
2. **The roadmap is a wayfinder map** in `docs/wayfinder/v1/`: one map, one file per ticket, with
   `blocked-by` edges. AFK tickets run unattended (afk means away from keyboard). HITL tickets (human
   in the loop) wait for the owner. Each later phase starts with a "Chart …" ticket that writes that
   phase's specs and tickets.
3. **Tests come first, from the spec.** workboy runs each ticket through these stages:
   1. Write failing tests from the ticket's acceptance criteria.
   2. Prove they fail.
   3. Implement without touching those tests.
   4. Run checks.
   5. Have an independent reviewer check the work.
   6. Fix anything found.
   7. Land the commit.

   Every test names the criterion it checks. A traceability script fails when a criterion has no
   test, and mutation testing in each phase audit shows whether the tests catch real breakage.
4. **Unattended means decide or park, never ask.** Workers decide routine questions and record each
   one in the commit's `Decisions:` line. They stop ("park") only on the escalate list in `AGENTS.md`.
   While workboy runs, guard prompts become denials, so a worker never hangs on a question nobody will
   answer.
5. **Commit report.** Every commit body has `Verification:`, `Decisions:` and `Docs:` lines, checked by
   the commit-msg hook.

## Consequences

- Positive:
  - No PR overhead.
  - The roadmap shows what's left at a glance.
  - Tests are written against the spec before the code exists.
- Trade-offs accepted:
  - A bad commit lands on `main` directly. Recovery is `git revert`, and the full gate runs before every landing.
  - GitHub CI runs after landing, not before.
- Revisit if: a second developer joins (then reintroduce short-lived branches with PRs).
