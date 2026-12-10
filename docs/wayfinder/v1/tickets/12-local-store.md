---
label: wayfinder:task
status: open
mode: afk
category: migration
assignee:
blocked-by: [02-test-harness]
may-edit: [Cargo.lock]
---
# Store mail locally in SQLite with search

## Question

Build the on-device store: the schema, its migrations, and full-text search that works for Arabic and
English.

## Acceptance criteria

- T12-AC1: One SQLite database per account. Messages are keyed by (folder, UIDVALIDITY, UID); sequence numbers are never stored.
- T12-AC2: Migrations are versioned, run on open, and a test opens a database made by every earlier version.
- T12-AC3: Headers and previews are stored at sync; bodies are fetched on demand and cached with a size cap and least-recently-used eviction.
- T12-AC4: Full-text search over from, to, subject and body. Arabic normalisation folds alef forms, taa marbuta, alef maqsura and removes diacritics and tatweel, so "إدارة" matches "اداره".
- T12-AC5: Search with 100,000 messages answers in under 200 ms on the CI Linux runner (benchmark test, marked slow).
- T12-AC6: A crash during a write never leaves a half-written message (WAL mode, transactions; test by killing a writer).
