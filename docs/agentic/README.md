# Working with AI agents in this repository

This repo is set up so that Claude Code (and other agents through `AGENTS.md`) can carry features from
idea to release with humans steering and reviewing. This page explains the system: what runs
automatically, which skills to use when, and how the setup improves over time.

## The layers

| Layer | Files | Loaded |
|---|---|---|
| Rules for every agent | `AGENTS.md` | Every session (Claude Code imports it through `CLAUDE.md`) |
| Claude workflow | `CLAUDE.md` | Every session |
| Area rules | `.claude/rules/*.md` (`paths:` frontmatter) | When matching files are read or edited |
| Procedures | `.claude/skills/*/SKILL.md` | On `/name`, or automatically when the description matches the task |
| Specialists | `.claude/agents/*.md` | When delegated (reviews run in parallel) |
| Enforcement | `.claude/hooks/*` + `.claude/settings.json`, `.githooks/`, CI | Always; agents can't skip them |
| Knowledge | `docs/domain/`, `docs/security/`, ADRs | On demand (skills point to them) |
| Ground truth | `fixtures/email/` + `manifest.json`, `scripts/dev-mail` | In tests |

## The golden path

```text
Unattended:   roadmap ticket ──workboy run──▶ write failing tests ─▶ implement ─▶ checks ─▶ review ─▶ land on main
Interactive:  idea ──/spec──▶ spec (AC-1..n) ──/adr──▶ decision ──▶ tickets ──/tdd · /fix-bug · /refactor · /commit──▶ main
```

Everything lands on `main`, one squashed commit per ticket ([ADR-0005](../decisions/0005-main-only-ticket-workflow.md)).
The roadmap is a wayfinder map in [docs/wayfinder/v1/map.md](../wayfinder/v1/map.md). Each ticket's
acceptance criteria (`T<nn>-AC<n>`) are the source for the tests, which are written before the code.
Workers decide routine questions and record them in the commit's `Decisions:` line; they park only on
the Escalate list in `AGENTS.md`. `/handoff` records progress in the ticket or plan.

## Skill catalog

| Skill | When to use it | Output |
|---|---|---|
| `/wayfinder` | A large effort needs a map of tickets | `docs/wayfinder/<map>/` |
| `/spec [idea]` | A new feature or a significant change | `docs/specs/NNNN-*.md` |
| `/adr [title]` | A costly-to-reverse or cross-cutting choice | `docs/decisions/NNNN-*.md` |
| `/threat-model [feature]` | The feature touches content, credentials, storage, network | threat-model section + SEC criteria |
| `/tdd [behavior]` | Logic-heavy work | tests + code, red-green-refactor |
| `/fix-bug [ticket]` | Any defect | regression test + fix + root-cause note |
| `/refactor [goal]` | A structural change without behavior change | small green commits |
| `email-protocols` | Auto-loads for protocol, sync, MIME or rendering work | routes to `docs/domain/` |
| `/email-fixture [case]` | A specific email shape matters | fixture + manifest expectations |
| `/dev-mail [cmd]` | Anything needing a mail server | running, seeded GreenMail |
| `/discover-mail-server [domain]` | Provisioning or connection issues | `docs/domain/server-profiles/<domain>.md` |
| `/verify-ui [flow]` | Any UI change | screenshots of the desktop window and the browser UI, LTR/RTL, light/dark |
| `/commit` | Committing | Conventional Commit with `Verification:`, `Decisions:`, `Docs:` |
| `/cut-release [ver]` | Releasing | changelog, tag from `main`, checklist |
| `/handoff` | Pausing work, or context is large | progress note + resume prompt |
| `/sync-docs` | After structural changes, before releases | docs that match reality |
| `/codify-lesson [what]` | A correction or an escaped bug | a test, hook, rule or doc that prevents a repeat |
| `/new-skill [name]` | A procedure keeps repeating | new validated skill |

## Subagents

`code-reviewer`, `security-reviewer`, `email-protocol-expert`, `platform-reviewer`, `ux-a11y-reviewer`
and `test-engineer` (which can edit tests), plus `tech-researcher` (cited research) and `product-owner` (checks specs, tickets and UI against the vision and the owner's preferences). Reviewers are
read-only and return findings in a fixed format (severity, file:line, evidence, fix, confidence), and
the main session verifies each finding before acting on it.  Launch the reviewers that match the changed paths, in parallel.

## Guardrails (hooks)

| Hook | Does | Bypass |
|---|---|---|
| SessionStart | Context snapshot (plan, stack status); `scripts/setup` in cloud sessions | none needed |
| PreToolUse: Bash | Denies force-push, pushes to main, `--no-verify`, catastrophic `rm`, `curl\|sh`, secret printing; asks before work-destroying git and remote deletes | a human runs the command themselves |
| PreToolUse: edits | Denies lockfiles and generated code; asks before editing guardrails, CI, accepted ADRs, existing fixtures | human confirmation |
| PostToolUse | Formats the edited file (stack formatter, when installed) | none |
| Stop | Runs `scripts/check --fast --changed`; blocks once on failure | `ISUPPLY_SKIP_STOP_CHECK=1` |
| git pre-commit / commit-msg | Secret scan, no real `.eml` outside fixtures, file-size limit, Conventional Commits, the `Verification:`, `Decisions:` and `Docs:` lines | none (`--no-verify` is blocked for agents) |

Every hook rule has a test in `scripts/tests/test_hooks.py`.

## Unattended runs

`workboy` builds one ticket at a time in a temporary worktree and lands it on `main`. While it runs,
`WORKBOY_RUN` is set, and any guard prompt that would ask a human becomes a denial, so a worker never
hangs on a question nobody will answer. The worker takes the safe alternative or parks the ticket.

## GitHub

CI runs after landing on `main` and calls the same scripts:

| Workflow | When | What |
|---|---|---|
| `ci.yml` | Every push to `main` (pushes that touch only `docs/` are skipped), manual dispatch | Linux: `scripts/check --full` (GreenMail integration tests), then `scripts/test --e2e-only` under Xvfb |
| `nightly.yml` | Daily at 02:30 UTC, only when `main` changed since the last nightly; manual dispatch always runs | Windows and macOS: `scripts/test` (build + unit tests), then `scripts/test --e2e-only` |

A newer push cancels the older run of the same workflow. Rust and pnpm caches keep a no-change run
short. When a script step fails, the log ends with `Failed: <step>` and GitHub shows an error
annotation naming the step. Dependabot proposes grouped weekly updates for cargo, npm and GitHub
Actions.

The PR-driven Claude workflows (`claude.yml`, `claude-review.yml`, `claude-triage.yml`) were removed:
the project works on `main` only and has no pull requests or issues to automate.

## How the system improves

- **`/codify-lesson`** after every correction turns lessons into tests, hooks, rules or docs.
- **`/sync-docs`** keeps docs truthful, and `scripts/agent/validate_config.py` (part of `scripts/lint`)
  keeps the agent config valid.
- New repeated procedures become skills (`/new-skill`). Recurring review findings become rules or lint
  checks.
- Stack-specific skills (a new module, dependency upgrades, platform build and signing) are added with
  `/new-skill` when a ticket shows the need.
