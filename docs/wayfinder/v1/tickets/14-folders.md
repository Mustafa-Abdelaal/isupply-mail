---
label: wayfinder:task
status: open
mode: afk
category: concurrency-sync
assignee:
blocked-by: [13-sign-in, 12-local-store]
may-edit: [Cargo.lock]
---
# Discover folders, including special and Arabic-named ones

## Question

List the account's folders and work out which one is Inbox, Sent, Drafts, Trash, Junk and Archive.

## Acceptance criteria

- T14-AC1: Folders come from LIST with SPECIAL-USE when the server offers it; otherwise English and Arabic name fallbacks pick the roles.
- T14-AC2: Modified UTF-7 names (including Arabic) decode and encode losslessly; the hierarchy delimiter is read from the server, never assumed.
- T14-AC3: Nested folders keep their parent; folders that vanish on the server are removed locally with their messages.
- T14-AC4: Integration test against the test mail server with nested and Arabic-named folders.
