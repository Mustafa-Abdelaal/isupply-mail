---
label: wayfinder:task
status: open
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
