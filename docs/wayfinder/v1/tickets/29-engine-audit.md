---
label: wayfinder:task
status: open
mode: afk
category: pattern-feature
assignee:
blocked-by: [10-mime-parsing, 11-html-safety, 12-local-store, 13-sign-in, 14-folders, 15-sync, 16-idle, 17-actions, 18-compose-and-send, 19-threading, 20-filters-and-junk, 21-engine-api]
---
# Audit the mail engine before building screens on it

## Question

Prove the engine's tests have teeth and the code is sound before phase 2 depends on it.

## Acceptance criteria

- T29-AC1: `scripts/mutants crate` on `mail-core`: every surviving mutant is either killed by a new test or listed with a reason in the resolution.
- T29-AC2: `security-reviewer`, `email-protocol-expert` and `code-reviewer` review the whole crate; every confirmed finding is fixed here or becomes a new ticket in this map.
- T29-AC3: Traceability check passes for tickets 10 to 21.
- T29-AC4: Line coverage of `mail-core` is at least 80% (reported, with the uncovered areas named).
