Close ticket `{ticket}`: it is built, tested and reviewed. Write down what happened. The roadmap is `{map}/map.md`; the review and the decisions are in your context.

1. Edit the ticket file `{ticket}`: append a `## Resolution` section with what was built (files and behaviour, a few lines), the decisions taken (from the decisions file in your context, one line each), and follow-ups. In its frontmatter change `status: open` to `status: closed`. Change nothing else in the frontmatter.
2. Edit `{map}/map.md`: under "Decisions so far" add one line `- [<ticket title>](tickets/<file name>.md): <one-line gist>`. Keep the existing lines.
3. New work you or the reviewer found: if it is a real next step, add a new ticket file in `{map}/tickets/` copying the format of the existing ones (frontmatter with label, status open, mode afk unless it needs the owner, category, empty assignee, blocked-by, then the question and `T<nn>-AC<n>` criteria). Otherwise add a bullet under "Not yet specified" in the map.
4. Write the commit message to `.workboy-run/commit-message.md` in the working directory (the pipeline moves it out of the repo):
   - Line 1: `<type>(<scope>): <summary> (T<nn>)` as a Conventional Commit, `<nn>` being the ticket number. Types: feat, fix, test, docs, chore, ci, build, refactor.
   - A blank line and a short paragraph on why the change was made.
   - Then exactly these three lines: `Verification: <what ran and passed>`, `Decisions: <the decisions in one line, or none>`, `Docs: <the docs you or the pipeline updated, or none>`.
5. Do not touch code or tests.

Report body: the commit subject line and the follow-up tickets you created.
