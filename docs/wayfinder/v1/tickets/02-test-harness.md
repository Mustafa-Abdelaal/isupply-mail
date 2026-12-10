---
label: wayfinder:task
status: closed
mode: afk
category: test-write
assignee:
blocked-by: [01-bootstrap-workspace]
may-edit: [scripts/, Cargo.lock, pnpm-lock.yaml, package.json]
---
# Build the test harness: fixtures, test mail server, UI, desktop E2E and mutation testing

## Question

Give every later ticket a ready place to put its tests, so the write-tests stage never has to invent
infrastructure. Nothing here tests features yet.

## Acceptance criteria

- T02-AC1: A Rust conformance runner in `crates/mail-core/tests/` reads `fixtures/email/manifest.json` and compares a summary against each `expect` block with the same rules as `scripts/tests/_support.py::conformance_errors`. Until the parser exists it runs against a stub that returns "not implemented", and the runner is listed as pending (reported, not failing) through one explicit list that ticket 10 empties.
- T02-AC2: A Rust integration helper starts from `scripts/dev-mail` (GreenMail) and gives each test its own fresh mailbox user, so tests never share state. Integration tests run only under `scripts/test --integration`.
- T02-AC3: UI tests: Vitest with Testing Library, and a mock of the Tauri command and event bridge so components can be tested without the Rust side.
- T02-AC4: Browser tests: Playwright runs the UI in a browser against the mocked bridge, with one smoke test.
- T02-AC5: Desktop E2E: WebdriverIO with the Tauri service (`@wdio/tauri-service`, embedded WebDriver provider) launches the real app with one smoke test that sees the window title; it works on Linux locally and on Windows and macOS in CI. The WebDriver plugin is compiled only into test builds (a Cargo feature that release builds never enable; a test proves the release build lacks it). `scripts/test --e2e` runs it.
- T02-AC6: Traceability: `scripts/agent/trace_acs.py` lists every acceptance-criterion ID (`T<nn>-AC<n>`) in closed tickets and the tests that mention it, and fails when a closed ticket's criterion has no test. `scripts/check` runs it.
- T02-AC7: Mutation testing: `scripts/mutants [crate|ui]` runs `cargo-mutants` and Stryker and writes a report under `target/mutants/`. Not part of `scripts/check` (it is slow); phase audits run it.
- T02-AC8: `docs/testing/strategy.md` is updated to the real tools and commands.

## Resolution

Built on 2026-12-09.

- `crates/mail-core/tests/`: the conformance runner (`support/conformance.rs`, with the `PENDING` list ticket 10 empties) and `support/devmail.rs::fresh_mailbox()`. Rust integration tests are `#[ignore]` and run under `scripts/test --integration`.
- `apps/desktop`: `mockBridge()` for Vitest and Testing Library, a Playwright smoke test, and a WebdriverIO smoke test of the real app behind the `e2e` Cargo feature. `scripts/test --e2e` runs both smoke tests.
- `scripts/agent/trace_acs.py` (run by `scripts/check`), `scripts/mutants [crate|ui]` with reports under `target/mutants/`, and an updated `docs/testing/strategy.md`.

Decisions:

- The runner lives in a support module, is proven with the Python reference parser, and adds `serde_json` as a dev-dependency.
- Rust integration tests are gated with `#[ignore]`; `--integration` runs them with `ISUPPLY_INTEGRATION=1`.
- E2E names: feature `e2e`, package scripts `test:browser` and `test:desktop`, specs under `apps/desktop/e2e/`.
- The bridge mock works with the real `invoke` and `listen`; `@tauri-apps/api` is a new dependency.
- Running the E2E smoke test on Windows and macOS in CI is left to ticket 03 (T03-AC2).
- Traceability counts only test files and `scripts/check` calls it directly; mutation reports go to `target/mutants/`.
- `tauri-plugin-wdio-webdriver` is pinned to the pre-release `=2.0.0-next.1`, because stable 1.x cannot resolve with Tauri 2.13.
- WebdriverIO stays on 9, which `@wdio/tauri-service` supports; one peer warning remains.
- `tauri-plugin-wdio` is left out, at the cost of warnings and about 10 s per E2E run.
- The browser build gets the mock through a Vite mode, so production builds never include it.
- Building the `e2e` feature without debug assertions is a `compile_error!`.
- `--e2e` runs in addition to the other tests, installs Chromium first, and `-k` does not filter it.
- `--integration -k` no longer fails when no Python integration test matches.
- Two protected tests stay byte-exact and are listed in `.prettierignore`.
- GreenMail's listener startup timeout is raised to 30 s.
- The pending-fixture report is accepted although it only shows with `--nocapture` or `--success-output`.

Follow-ups: ticket 03 runs the E2E smoke test in CI; the cleanup item is under "Not yet specified" in the map.
