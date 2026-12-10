---
label: wayfinder:task
status: open
mode: afk
category: concurrency-sync
assignee:
blocked-by: [15-sync, 10-mime-parsing]
may-edit: [Cargo.lock]
---
# Write and send mail through a durable outbox

## Question

Build messages correctly and make sure a sent message is never lost and never sent twice.

## Acceptance criteria

- T18-AC1: Composed messages have a text and HTML alternative, attachments with RFC 2231 filenames, correct `In-Reply-To` and `References` for replies, and no `Bcc` header (Bcc only in the envelope).
- T18-AC2: Sending puts the message in a durable outbox first; a send survives an app crash or restart.
- T18-AC3: Undo send: a send waits 10 seconds (setting) before going to the server and can be cancelled in that window.
- T18-AC4: Temporary failures retry with backoff; permanent failures show a plain reason. If the connection drops after the message data was sent, the outcome is "unknown" and the message is never resent automatically.
- T18-AC5: After sending, a copy goes to Sent unless the provisioning profile says the server does it; replies set `\Answered`, forwards set `$Forwarded`.
- T18-AC6: Drafts autosave every 5 seconds of change to the Drafts folder, replacing the previous draft copy.
- T18-AC7: Header injection: CR or LF in any user-supplied header value is rejected (test with hostile strings).
- T18-AC8: Integration tests against the test mail server for send, Sent copy and drafts.
