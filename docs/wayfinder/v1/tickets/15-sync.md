---
label: wayfinder:task
status: open
mode: afk
category: concurrency-sync
assignee:
blocked-by: [14-folders]
may-edit: [Cargo.lock]
---
# Sync folders: first download, updates, and server resets

## Question

Keep the local store in step with the server cheaply and correctly.

## Acceptance criteria

- T15-AC1: First sync of a folder downloads the newest 500 headers and previews first, then backfills older ones in the background, newest first.
- T15-AC2: Later syncs fetch only new messages (UIDNEXT), flag changes and deletions; with CONDSTORE they use MODSEQ, without it they compare UID lists.
- T15-AC3: A changed UIDVALIDITY discards that folder's cached messages and resyncs it; nothing from the old UIDs leaks into the new view.
- T15-AC4: At most two IMAP connections per account at any time.
- T15-AC5: Sync emits events (folder counts changed, messages added, changed, removed) that the UI layer can subscribe to.
- T15-AC6: Integration tests against the test mail server: new mail, flag change from another client, deletion from another client, UIDVALIDITY reset.
