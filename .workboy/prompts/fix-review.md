Fix the findings of the review of ticket `{ticket}`. The review is in your context. This is fix round {visit}; there is at most one more after it.

- Work through the findings one by one. Fix real problems. If a finding is wrong, say so in your report with the evidence (the code or criterion that shows it).
- Never edit the files in `protected-tests.txt` (in your context) and never weaken a test. If a finding is a missing test for a criterion, add it in a new test file, named with the lower-case criterion ID as the other tests are.
- Make the smallest change per finding. Follow AGENTS.md and update the docs that describe what you changed.
- Record decisions as the section "When something is unclear" says.
- Run only the tests you touched, through the wrappers under "Running commands". The pipeline runs all checks after you.

Report body: per finding number, fixed or disputed, what you changed or why you disagree.
