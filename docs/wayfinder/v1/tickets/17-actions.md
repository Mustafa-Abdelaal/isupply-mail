---
label: wayfinder:task
status: open
mode: afk
category: concurrency-sync
assignee:
blocked-by: [15-sync]
may-edit: [Cargo.lock]
---
# Flag, move and delete with undo, even offline

## Question

Let the user change messages instantly, even offline, and make the server catch up safely.

## Acceptance criteria

- T17-AC1: Each action (read, unread, flag, unflag, move, archive, delete, junk, not junk) changes the local store at once and adds a row to a durable operation log.
- T17-AC2: The log is applied to the server in order per account; it survives an app restart.
- T17-AC3: Undo within 10 seconds cancels an action that hasn't reached the server, or applies the reverse action if it has.
- T17-AC4: A permanent server failure rolls the local change back and emits an error event with a plain message key.
- T17-AC5: MOVE is used when offered; otherwise COPY, flag deleted, and UID EXPUNGE (or EXPUNGE only when no other deleted messages would be lost).
- T17-AC6: Delete moves to Trash; deleting inside Trash removes permanently after confirmation (confirmation is a UI concern; the engine exposes both).
