Build the ticket `{ticket}` so that its tests pass. The roadmap is `{map}/map.md`. The test writer's report is in your context.

- Read the ticket, `AGENTS.md`, the `docs/domain/` pages and ADRs the ticket names, and `docs/security/threat-model.md` if you touch mail content, credentials, network or storage.
- The tests already exist and fail. The files listed in `protected-tests.txt` (in your context) are protected: never edit, move or delete them, and never weaken an assertion. If you think a test is wrong, that is a stop condition: end with `STATUS: BLOCKED` and name the test and why.
- Make the smallest change that satisfies the ticket's criteria. No extra features, no unrelated refactoring, no new dependency unless the ticket or an ADR names it.
- Follow every rule in AGENTS.md. Where AGENTS.md lists conditions to stop on (asking the human first), end with `STATUS: BLOCKED` and say which one. For every other open question, decide yourself and record it as the section "When something is unclear" says.
- Run the tests through the wrappers listed under "Running commands", for example `test -k t<nn>_ac`. Do not run the whole project's checks; the pipeline does that after you.
- Update the docs that describe what you changed (AGENTS.md rule 15).
- Never touch paths the repo protects (hooks, CI, guardrails, accepted ADRs, lockfiles) unless the ticket's `may-edit` list allows it.

Report body: per criterion ID, done or not done and why; files created and changed; decisions you made; what the reviewer should look at first.
