# scripts/: the stable command interface

Agents, git hooks, Claude Code hooks, skills, CI and humans all call these scripts and nothing else.
That keeps behavior identical everywhere. The app scripts find `~/.cargo/bin` and `~/.local/bin` themselves,
and install missing JS packages first, so they work in a fresh git worktree.

| Script | Purpose | Flags |
|---|---|---|
| `check` | Quality gate: `fmt --check` + `lint` + `test` + criterion traceability | `--fast`, `--changed`, `--full` (+ integration) |
| `lint` | Agent-config validator, shellcheck, Python syntax, actionlint, cargo clippy, ESLint, `tsc -b` | `--changed` |
| `test` | Repo tooling, hook and fixture tests; `cargo nextest` (or `cargo test`) and Vitest | `-k PATTERN`, `--integration`, `--integration-only`, `--e2e`, `--e2e-only`, `--fast` |
| `mutants` | Mutation tests (cargo-mutants, Stryker), reports in `target/mutants/`; slow, not in `check` | `crate`, `ui` |
| `fmt` | rustfmt and Prettier (fixtures and docs are never formatted) | `--check`, `--changed`, `[files]` |
| `dev` | Run the app (`desktop`; `web`, `android`, `ios`, `server` arrive with later tickets) | |
| `dev-mail` | Local GreenMail server: `up`, `seed`, `reset`, `send`, `status`, `logs`, `down` | |
| `setup` | Idempotent setup: git hooks path, permissions, dependencies, doctor | `--quiet` |
| `doctor` | Toolchain check with install hints | `--quiet` |

The tests that plant a violation to prove each script fails take minutes. They run only when the script
wiring differs from `origin/main`, with `ISUPPLY_SLOW=1`, or with `scripts/test -k t01`.

Every script supports `--help`.

## Email tools (`scripts/email/`, Python stdlib)

| Tool | Use |
|---|---|
| `inspect_eml.py FILE [--json] [--body]` | Explain a message: headers, MIME tree, body choice, attachments, risky HTML |
| `anonymize_eml.py IN -o OUT [--redact-text]` | Make a real message safe to commit as a fixture |
| `discover.py DOMAIN [--json]` | Candidate IMAP/SMTP settings via autoconfig, ISPDB, SRV, MX |
| `probe_server.py --imap H:P --smtp H:P` | TLS, certificate, capabilities, auth mechanisms, folders |
| `seed_mailbox.py seed\|send\|status` | Dev-server data (used by `dev-mail`; refuses non-local hosts) |
| `emaillib.py` | Reference parser: the conformance oracle |

## Other

- `agent/validate_config.py` validates skills, agents, rules, settings, memory imports, doc links,
  ADRs and fixture hygiene.
- `agent/trace_acs.py` lists the acceptance criteria of closed tickets with their tests, and fails when
  one has none (run by `check`).
- `github/sync-labels.sh` creates or updates the repository labels from `.github/labels.yml`.
- `tests/` holds the unittest suites for everything above (`scripts/test`).
- `lib/common.sh` holds shared bash helpers (bash 3.2 compatible).
