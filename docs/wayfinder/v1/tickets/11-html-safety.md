---
label: wayfinder:task
status: open
mode: afk
category: pattern-feature
assignee:
blocked-by: [10-mime-parsing]
may-edit: [Cargo.lock]
---
# Make HTML email safe to show

## Question

Turn an HTML body into something safe to show in the reader, and report what was risky.

## Acceptance criteria

- T11-AC1: A risk report lists dangerous constructs, remote resources, tracking pixels and links whose text and target differ, matching the manifest's `html_*` expectations for every fixture.
- T11-AC2: Sanitising keeps formatting (tables, inline styles that are safe, images) and removes scripts, event handlers, forms, iframes, objects, `javascript:` and `data:` URLs except inline images, and CSS that can fetch or execute.
- T11-AC3: Remote images and CSS are blocked by default and allowed per message or per sender; a blocked count is reported so the UI can show "images blocked".
- T11-AC4: `cid:` references are rewritten to an app-internal URL scheme that serves the inline part.
- T11-AC5: Links open outside the app, with `rel="noopener noreferrer"`; message content is wrapped with `dir="auto"`.
- T11-AC6: A hostile corpus (OWASP XSS cheat sheet strings, mutation XSS samples) produces no executable output.

## Notes

Read `docs/domain/html-email.md` and the threat model. `security-reviewer` reviews this ticket.
