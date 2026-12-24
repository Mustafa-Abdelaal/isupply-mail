---
label: wayfinder:task
status: open
mode: afk
category: pattern-feature
assignee:
blocked-by: [10-mime-parsing]
---
# Give the app the content of attachments and inline parts

## Question

The parser lists attachments, inline parts and attached messages by name, type and size only. Let
`mail-core` return the content of one of them, so staff can open and save files and the reader can show
inline images.

## Acceptance criteria

- T22-AC1: For a part in the parsed lists (attachment, inline part or attached message), the engine returns its decoded content, byte for byte, for every such part in the fixtures.
- T22-AC2: Asking for a part that does not exist, or that is damaged, gives a typed result and never a crash or another part's content.
- T22-AC3: A neutralised attachment name is at most 255 bytes of UTF-8 and keeps its extension, so it can be saved on every desktop.
- T22-AC4: Reading the content of a 20 MB attachment stays under a memory budget stated in the test.

## Notes

Read `docs/domain/mime.md` and the threat model first. Ticket 11 serves inline parts through `cid:` URLs.
