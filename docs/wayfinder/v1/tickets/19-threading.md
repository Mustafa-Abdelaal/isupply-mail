---
label: wayfinder:task
status: open
mode: afk
category: pattern-feature
assignee:
blocked-by: [15-sync]
may-edit: [Cargo.lock]
---
# Group messages into conversations

## Question

Group messages into conversations the way people expect.

## Acceptance criteria

- T19-AC1: Threads are built from Message-ID, In-Reply-To and References, across folders (Sent replies join their thread).
- T19-AC2: Messages without references join by normalised subject only within 7 days and the same participants.
- T19-AC3: Quoted text in a reply is detected so the UI can collapse it.
- T19-AC4: Threading 100,000 messages takes under 2 seconds (slow benchmark test).
