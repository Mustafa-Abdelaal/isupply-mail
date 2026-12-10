---
label: wayfinder:task
status: open
mode: afk
category: pattern-feature
assignee:
blocked-by: [13-sign-in, 15-sync, 17-actions, 18-compose-and-send]
may-edit: [Cargo.lock]
---
# Give the UI one typed interface to the engine

## Question

Expose the engine to the desktop UI through Tauri commands and events, with TypeScript types generated
from Rust.

## Acceptance criteria

- T21-AC1: Every UI need in requirements R-01 to R-15 maps to a command or event; the list lives in `docs/architecture/engine-api.md`.
- T21-AC2: TypeScript types are generated from the Rust types; a test fails when the generated file is out of date.
- T21-AC3: Errors cross the bridge as a typed error with a message key, never as raw server text with possible personal data.
- T21-AC4: The Tauri layer holds no mail logic: every command is a thin call into `mail-core` (checked by review and by a test that the app crate has no IMAP or MIME dependency).
