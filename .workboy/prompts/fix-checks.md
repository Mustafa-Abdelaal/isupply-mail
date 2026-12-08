The pipeline's checks failed. The output is in your context as `checks-latest.md` (only its end). This is fix round {visit}.

- Fix the cause in the code. Make the smallest change that fixes the failure.
- If the output was cut before the real error, run that one check again through its wrapper (see "Running commands") to see it.
- Never edit the files in `protected-tests.txt` (in your context) and never weaken, skip or delete a test or an assertion. If the output says a protected test file changed, undo your change to it by hand. If a protected test itself is wrong, end with `STATUS: BLOCKED` and say why.
- Follow AGENTS.md. Record decisions as the section "When something is unclear" says.
- Run again only what failed, to confirm, then stop. The pipeline runs all the checks again after you.

Report body: for each failure, the cause in one or two sentences, what you changed, and what you ran again with its result.
