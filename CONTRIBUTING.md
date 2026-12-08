# Contributing

Humans and agents follow the same process. The rules are in [AGENTS.md](AGENTS.md), and the agent
workflow is in [docs/agentic/README.md](docs/agentic/README.md).

## Setup

```bash
scripts/setup     # enables git hooks (.githooks), checks your toolchain
scripts/doctor    # re-check tools any time
```

Required: git, bash (Git Bash on Windows), Python 3.9+. Recommended: jq, gh, shellcheck, Docker.

## Flow

1. **Ticket first.** Work comes from a roadmap ticket in `docs/wayfinder/` (or a `/spec` that becomes tickets).
2. **Work on `main`.** There are no feature branches or pull requests ([ADR-0005](docs/decisions/0005-main-only-ticket-workflow.md)).
3. **Commits** use [Conventional Commits](https://www.conventionalcommits.org): `feat(sync): add QRESYNC path`,
   with `Verification:`, `Decisions:` and `Docs:` lines in the body. The `commit-msg` hook enforces both.
4. **Gate**: `scripts/check` must be green, plus `scripts/check --full` for protocol and sync work.
5. **One squashed commit per ticket.** Never force-push or skip hooks.

## Ground rules

- Never commit secrets or real email. `.eml` files belong only in `fixtures/email/`, synthetic or
  anonymized. The pre-commit hook scans for secrets.
- Tests come with every behavior change; bug fixes start with a failing test.
- Architecture decisions go in an ADR (`/adr`).
- Keep docs true in the same PR.
