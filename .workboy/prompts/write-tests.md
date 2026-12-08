Write the failing tests for this ticket, from its acceptance criteria only. The ticket is `{ticket}`; the roadmap is `{map}/map.md`.

- Read the ticket, the map's notes, `AGENTS.md`, `docs/testing/strategy.md`, the `docs/domain/` pages the ticket names and any ADR it links. Read the existing test harness and mirror it.
- Write one or more tests for every criterion `T<nn>-AC<n>` in the ticket. Never skip a criterion silently.
- Name each test so it contains the lower-case ID, for example `t15_ac3_fetch_resumes_after_uidvalidity_change` (Rust) or `it("t15_ac3 refuses ...")` (TypeScript), and put the exact ID in a comment above it, for example `// T15-AC3`. The first is how the pipeline finds your tests, the second is how the traceability script finds them.
- Put the tests in their own files (for example `crates/<crate>/tests/*.rs`, `*.test.ts`, `scripts/tests/test_*.py`). Never write tests inside a source file that the implementation will edit.
- Test behaviour from the criterion, not the shape of code you imagine. Every test must be able to fail. Do not weaken or drop an assertion because the code does not exist yet.
- Write no implementation. Add only the smallest stubs that let the tests compile (empty types, functions that return "not implemented").
- You may run `cargo check --tests` or the equivalent to make sure the tests compile. Do not try to make them pass.
- Write the list of the test files you created or changed, one repo-relative path per line, to `.workboy-run/protected-tests.txt` in the working directory. The pipeline moves it out of the repo itself.
- If a criterion cannot be tested, or the ticket contradicts an ADR, follow AGENTS.md: end with `STATUS: BLOCKED` and say why.

Report body: the test files, a table of criterion ID to test name, the stubs you added, and any criterion you could not cover and why.
