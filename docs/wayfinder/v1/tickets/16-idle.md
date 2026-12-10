---
label: wayfinder:task
status: open
mode: afk
category: concurrency-sync
assignee:
blocked-by: [15-sync]
may-edit: [Cargo.lock]
---
# Hear about new mail straight away, and recover from dropped connections

## Question

Get new mail into the app within seconds while it's open, and survive sleep, network changes and
server restarts.

## Acceptance criteria

- T16-AC1: IDLE on the Inbox when the server supports it, renewed before 29 minutes; polling every 2 minutes otherwise.
- T16-AC2: A dropped connection reconnects with backoff (1 s doubling to 5 min, with jitter) and resyncs.
- T16-AC3: Going offline is detected and reported as a state; coming back triggers a sync.
- T16-AC4: Integration test: a message delivered to the test mail server appears in the store within 5 seconds.
