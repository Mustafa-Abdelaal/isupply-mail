---
label: wayfinder:task
status: open
mode: afk
category: design-decision
assignee:
blocked-by: [21-engine-api]
---
# Chart the desktop app: specs and tickets for every screen

## Question

Write the specs and build tickets for the desktop app, so phase 2 can run unattended.

## What to produce

- Specs in `docs/specs/` with `/spec`, one per area: sign-in; app shell and folder list; message list; reader; conversation view; compose (reply, forward, attachments, signature); search; settings (signature, filters, junk lists, undo-send delay); notifications and tray; keyboard shortcuts; i18n with Arabic RTL; light and dark themes; accessibility.
- Each spec's acceptance criteria are testable by Vitest, Playwright (mocked bridge) or desktop E2E, and say which.
- Build tickets in this map (numbers 31 to 38), each sized for one workboy run, wired with `blocked-by`, plus `39-desktop-audit`.
- The `product-owner` agent checks the specs against `docs/product/owner-preferences.md` ("when in doubt, do what Thunderbird does"); its findings are fixed before closing.

## Notes

Needs Opus (design work). Thunderbird and Outlook are the reference for familiar behaviour. Read `.claude/rules/ui.md`.
