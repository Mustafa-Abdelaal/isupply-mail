---
label: wayfinder:task
status: open
mode: afk
category: pattern-feature
assignee:
blocked-by: [02-test-harness]
may-edit: [Cargo.lock]
---
# Parse messages and pass the fixture conformance suite

## Question

Build the message parser in `mail-core` so every message in `fixtures/email/manifest.json` gives
exactly the expected summary.

## Acceptance criteria

- T10-AC1: Parsing produces the summary fields the manifest checks: subject, normalized subject, date, message id, in-reply-to, references, from, to, cc, preferred body, text and HTML bodies, attachments, inline parts, attached messages and calendar invites.
- T10-AC2: All 19 fixtures pass the conformance runner from ticket 02, and the runner's pending list is empty.
- T10-AC3: Encoded words, RFC 2231 filenames and the charsets in the corpus (including Arabic and legacy encodings) decode correctly; a malformed part never fails the whole message.
- T10-AC4: Attachment filenames are neutralised (path separators, control characters, bidi overrides, reserved Windows names) as fixture 019 expects.
- T10-AC5: Parsing a 25 MB message with a 20 MB attachment stays under a memory budget stated in the test.

## Notes

Read `docs/domain/mime.md` and `fixtures/email/README.md` first. A new email shape needs a new fixture (`/email-fixture`).
