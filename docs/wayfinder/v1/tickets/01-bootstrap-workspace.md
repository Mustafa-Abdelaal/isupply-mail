---
label: wayfinder:task
status: closed
mode: afk
category: tooling-meta
assignee:
blocked-by: []
may-edit: [scripts/, .workboy.toml, Cargo.toml, Cargo.lock, pnpm-lock.yaml, package.json, pnpm-workspace.yaml, rust-toolchain.toml]
---
# Bootstrap the Rust, Tauri and React workspace and wire the scripts

## Question

Build the empty but working project skeleton the rest of the map stands on, following
[ADR-0002](../../../decisions/0002-technology-stack.md), and connect every `scripts/*` command to it.

## Acceptance criteria

- T01-AC1: A Cargo workspace at the repo root holds `crates/mail-core` (library, no UI or Tauri dependency) and the Tauri 2 app crate `apps/desktop/src-tauri`.
- T01-AC2: `apps/desktop` is a pnpm workspace package with React and TypeScript on Vite; `scripts/dev desktop` opens a window showing the app name from the i18n catalogue (English and Arabic entries exist).
- T01-AC3: `scripts/fmt --check`, `scripts/lint` and `scripts/test` run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run` (or `cargo test`), Prettier, ESLint, `tsc -b` and Vitest. Each fails on a planted violation (prove with a throwaway check in the ticket's test, not a committed violation).
- T01-AC4: No `STACK:` marker is left in `scripts/`, `.claude/hooks/` or docs. "Stack ready" is detected from the workspace `Cargo.toml`, not from ADR-0002's status line.
- T01-AC5: `scripts/setup` and `scripts/doctor` check and explain the toolchain (rustup toolchain from `rust-toolchain.toml`, Node from `.nvmrc`, pnpm, the Tauri Linux libraries, Docker for the test mail server), printing the exact install command for anything missing.
- T01-AC6: `.workboy.toml` at the repo root names the `scripts` profile, the pipeline, the tools (`check`, `test`, `lint`, `fmt`), `CARGO_TARGET_DIR` shared across runs, and the commit trailers.
- T01-AC7: `scripts/check` is green on a fresh clone after `scripts/setup`.

## Notes

- Run by hand, not by the queue: its red stage has no test runner to prove failure with yet. The formatter mapping in `.claude/hooks/format-file.sh` is part of the guardrails, so that edit is made interactively with the owner's confirmation.

- Versions: pin the toolchain in `rust-toolchain.toml`; JS versions in the pnpm catalogue. Adding dependencies is pre-approved for this ticket only when ADR-0002 or ADR-0006 names them.
- `crates/mail-core` must stay usable by a future server (no Tauri types in its public API; async code is `Send`).

## Resolution

Built by hand on 2026-12-09. The Cargo and pnpm workspaces exist, every `scripts/*` command runs the
app's formatters, linters and tests, and `scripts/dev desktop` opens the window.

- Rust-to-TypeScript types will use `ts-rs`; the dependency arrives with the first generated type.
- `i18next` and `react-i18next` are the translation libraries.
- `cargo test` is used when `cargo-nextest` is not installed.
- "No `STACK:` marker left in docs" does not cover the accepted ADR and the roadmap files that describe
  the convention. `.github/` still has markers, and CI fails until the CI ticket installs pnpm and the
  Tauri libraries there.
