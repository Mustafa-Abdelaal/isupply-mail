---
label: wayfinder:task
status: closed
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

## Resolution

Built in `crates/mail-core` (affects windows, macos, linux, android, ios and web through the shared engine):

- `src/mime.rs`: `mail_core::mime::parse(raw)` always returns a `Message` with the summary fields and records
  problems as defects, with limits on depth, part count and text size. Built on `mail-parser`.
- `src/filename.rs`: neutralises attachment names.
- `src/html.rs`: `risk_report` lists what is risky in an HTML body. It reports and does not sanitise.
- Tests: all 19 fixtures pass the conformance runner with an empty pending list; hand-written cases cover
  charsets, hostile input, body choice, names and a 64 MiB peak-heap budget.
- `docs/domain/mime.md` states the limits and where the app differs from the reference script.

Decisions:

- A first version of the HTML risk report is built here, because the answer key needs it; ticket 11 keeps sanitising.
- `parse` cannot fail: problems are recorded inside the `Message`. Attachments carry name, type and size, not content.
- A neutralised name is safe and keeps its real extension; tests do not demand exact replacement characters.
- Memory budget: at most 64 MiB of added peak heap for a 20 MB attachment (about 29 MB as an email).
- Legacy encodings named in the MIME notes are required too, and `iso-8859-1` is read as `windows-1252`.
- Extra test emails are written inside the tests; the 19 fixtures are unchanged.
- `html5ever` reads the HTML for the risk report.
- East Asian legacy charsets are decoded through `mail-parser`'s `full_encoding` (owner decision, 2026-12-24; adds `encoding_rs`).
- Names keep only the last path segment, replace `<>:"|?*` with `_`, collapse `..` and prefix reserved names with `_`; long names are not shortened.
- A multipart that cannot be split shows as plain text; parts past 20 levels or 500 parts are not opened.
- A fake link is reported with its real host (`evil.com`, not `bank.com@evil.com`).
- Extra text or HTML blocks are listed as attachments, so nothing is dropped.
- Each body and calendar invite is cut at 1 MiB of decoded text, with a defect.
- Raw 8-bit headers are read in the first declared text charset (an attached email uses its own), else windows-1256.
- Link checks are stricter than the reference: one or three slashes, and a space before `@`, are caught.
- Plain and HTML are paired only as branches of one `multipart/alternative`; otherwise the first block is the body.
- A blank body gives way to a later block with content; the blank part stays in the attachment list.
- No new fixture for the blank-part shape; it is covered by tests.
- A blank HTML version gives way to a plain version with words in it; both stay available.

Follow-ups:

- [Give the app the content of attachments and inline parts](22-attachment-content.md) (also shortens very long names).
- Under "Not yet specified" in the [map](../map.md): the cost of one tag with very many attributes, and a
  fixture for blank body parts.
