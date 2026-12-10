---
label: wayfinder:task
status: open
mode: afk
category: pattern-feature
assignee:
blocked-by: [17-actions]
may-edit: [Cargo.lock]
---
# Sort mail with filters, and catch junk

## Question

Run the user's filters on new mail and keep junk out of the Inbox.

## Acceptance criteria

- T20-AC1: Filters have conditions (from, to, cc, subject, body, size, has attachment; all or any) and actions (move, mark read, flag, junk, delete, stop), in user order. They run on new Inbox mail, and on demand for a folder.
- T20-AC2: Junk verdicts come first from the server's spam headers, then the user's block and allow lists, then a Bayesian classifier on hashed tokens trained by "Junk" and "Not junk" (with untraining when the user changes their mind).
- T20-AC3: A message from an allowed sender is never junked; a blocked sender always is.
- T20-AC4: Filters and junk decisions go through the operation log from ticket 17, so they are undoable and survive restarts.
