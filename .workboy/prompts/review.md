Review the work on ticket `{ticket}` as an independent reviewer. This is review round {visit}. You cannot run tests; the pipeline's checks (`scripts/check`) passed on this exact state.

- Read the ticket's acceptance criteria, `{map}/map.md`, `AGENTS.md`, the `docs/domain/` pages and ADRs the ticket names, and `docs/security/threat-model.md` when mail content, credentials, network or storage are touched.
- Read the real diff: `git diff {diff_range}`. Read the changed files as they are now, not only the diff.
- For every criterion `T<nn>-AC<n>`, find its test and read it. Say whether the test would fail if the behaviour broke. A test that asserts nothing, asserts a constant, or only checks that code runs is a finding.
- Check the code against the criteria and every rule in AGENTS.md: hostile input, credentials, TLS, protocol quoting, UIDVALIDITY, data loss, i18n and RTL, accessibility, the platforms the change affects, docs kept true.
- Check that the implementation did not change the files listed in `protected-tests.txt` (in your context) after they were written.
- If an earlier review is in your context, first say for each earlier finding whether it is fixed, then review only what changed since.
- Report only real problems: bugs, missing coverage of a criterion, rule violations. No style opinions.

Report: line 1 `STATUS: DONE`. Line 2 `VERDICT: PASS` when nothing needs fixing, otherwise `VERDICT: FINDINGS`. Then, for FINDINGS, a numbered list: file and line, what is wrong, what a fix looks like. For PASS, one short paragraph on what you checked.
