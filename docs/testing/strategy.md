# Testing strategy

Tests are how agents prove their work. Every tier runs through the stable scripts, so local and CI
behavior are identical.

## Tiers

| Tier | What | Where / tool | Runs in |
|---|---|---|---|
| **Unit** | Pure logic: parsing helpers, threading, state, outbox decisions | `cargo nextest` (or `cargo test`) and Vitest; repo tooling uses `unittest` | `scripts/test` (every commit; Stop hook with `--fast`) |
| **UI components** | Components and their calls into the Rust side | Vitest + Testing Library, with the mock Tauri bridge | `scripts/test` |
| **Fixture conformance** | Every message in `fixtures/email/manifest.json` interpreted exactly as expected | Reference: `scripts/tests/test_fixtures.py`; app: `crates/mail-core/tests/conformance.rs` | `scripts/test` |
| **Integration** | Real IMAP/SMTP behavior: sync, IDLE, send, folders, flags, UIDVALIDITY changes | `scripts/dev-mail` (GreenMail) + tests named `*integration*` | `scripts/test --integration`, `scripts/check --full`, CI `linux` job |
| **Platform/adapter contract** | Each platform adapter satisfies the same interface tests | Added with the first adapter | CI platform jobs |
| **E2E / UI** | Critical flows: sign-in, read, compose and send, search, offline | Playwright (browser, mock bridge) and WebdriverIO (real app); `/verify-ui` screenshots | `scripts/test --e2e`, before release; CI runs `scripts/test --e2e-only` on pushes to `main` (Linux) and nightly (Windows, macOS) |
| **Mutation** | Do the tests notice changed code? | `cargo-mutants` (engine) and Stryker (UI); reports in `target/mutants/` | `scripts/mutants [crate\|ui]`, in phase audits; not in `scripts/check` |
| **Traceability** | Every criterion of a closed ticket has a test | `scripts/agent/trace_acs.py` | `scripts/check` |
| **Security** | Hostile fixtures through the sanitizer, header-injection strings, limits | Unit + conformance | `scripts/test` |
| **Performance** | 100k-message folder, cold start, open message | `scripts/dev-mail seed --bulk N` + benchmarks | Before release, and on demand |

## Where a new test goes

- **Engine**: `crates/mail-core/tests/`. Shared helpers are in its `support/` folder; include one with
  `#[path = "support/devmail.rs"] mod devmail;`.
- **Conformance**: until the parser exists, every fixture is in `PENDING` in
  `crates/mail-core/tests/support/conformance.rs` (reported, not failing). Ticket 10 wires `summarize`
  to the parser and empties the list.
- **Mail server**: call `fresh_mailbox()` from `support/devmail.rs` for a new user per test, mark the
  test `#[ignore = "integration: scripts/test --integration"]` and put `integration` in its name.
  Start the server first with `scripts/dev-mail up`.
- **UI component**: `apps/desktop/src/**/*.test.tsx`. `mockBridge()` from `src/test/bridge.ts` answers
  `invoke` and emits events; call `reset()` after each test.
- **Browser**: `apps/desktop/e2e/browser/*.spec.ts`. The page runs with the mock bridge
  (`vite --mode browser-test`). The first run downloads Chromium.
- **Desktop**: `apps/desktop/e2e/desktop/*.e2e.ts`. `scripts/test --e2e` builds a debug app with the
  Cargo feature `e2e` (embedded WebDriver server, never in release builds) and drives it. On Linux
  without a display it uses `xvfb-run`.
- **Traceability**: mention the criterion ID (`T02-AC1` or `t02_ac1`) in the test.

## Rules

- **Behavior changes come with tests, and bug fixes with a red-then-green regression test.** See
  `.claude/rules/tests.md`.
- **Parsing or rendering changes come with fixtures.** The corpus is the shared answer key, so add
  shapes with `/email-fixture`.
- **No mocks for the mail server** in integration tests. Use the dev server, and add a Dovecot profile
  when extension behavior (CONDSTORE/QRESYNC/SPECIAL-USE) needs coverage.
- **Deterministic**: injected clocks, seeded randomness, no sleeps, unique data per test.
- **Fast feedback**: `scripts/check --fast` should stay under about a minute. Slow suites go in the
  integration or E2E tiers.

## Coverage targets

The app core (sync, MIME, outbox, threading) gets ≥ 80% line coverage and 100% of the fixture corpus.
UI is covered by E2E on critical flows plus screenshot review. Coverage is a signal, not a goal: a
test that asserts nothing doesn't count.
