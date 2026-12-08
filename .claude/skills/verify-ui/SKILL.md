---
name: verify-ui
description: Run the iSupply Mail desktop app and visually verify a UI change — screenshots of the Tauri window (WebdriverIO) and of the UI in a browser (Playwright), in LTR and RTL (Arabic), light and dark, narrow and wide, against seeded dev mail — plus keyboard-only and screen-reader checks. Use after any UI change, or when asked to run, see or screenshot the app.
argument-hint: "[screen or flow to check]"
---

# Verify the UI in the running app

Flow to check: `$ARGUMENTS`

## 1. Prepare data and the app

1. Run `scripts/dev-mail up && scripts/dev-mail reset` so the mailbox holds the whole fixture corpus:
   Arabic, HTML, attachments, threads, hostile mail. Add `--bulk 2000` when checking scrolling and
   performance.
2. Start the app with `scripts/dev desktop`. Sign in as `alice@isupply.test` / `alice-dev-pw` against
   `127.0.0.1:3143` / `:3025`. If `apps/desktop` does not exist yet, report that there is no app to
   verify and stop.

## 2. Capture the matrix

Two surfaces, because they catch different problems:

- **The Tauri window**, driven by WebdriverIO with the Tauri service (`scripts/test --e2e`). This is
  the real webview of the operating system, so it shows webview-specific rendering. On Linux that is
  WebKitGTK, the weakest of the three.
- **The UI in a browser**, driven by Playwright against the Vite dev server with a mocked bridge. It is
  fast and covers layout and states.

Capture each relevant screen at:

| Variant | Settings |
|---|---|
| Narrow | 390×844 (the phone layout the mobile app will use) |
| Wide | 1440×900 |
| RTL | Arabic locale (`ar-EG`), `dir=rtl` |
| Dark | `prefers-color-scheme: dark` |

Screens to cover when relevant: the message list (unread, flagged and attachment indicators, long
Arabic subjects); the reader with the HTML newsletter (remote images blocked plus the banner to load
them), the XSS fixture (nothing executes, no layout escape) and the inline-image fixture; compose (RTL
typing, attachments, send progress, offline outbox); and settings. Save the images in the scratchpad
or `.scratch/`, never committed.

## 3. Behavior checks

- Keyboard only: tab order, visible focus, shortcuts, and no traps in dialogs or the message frame.
- Screen reader: names and roles on list rows, buttons and toggles. Use axe-core in the browser run.
- States: empty folder, loading, server error, offline, and a 100k-message folder (virtualized, no jank).
- Text: 200% OS font scaling, long names, mixed bidi (`PO-2026-0117` inside Arabic sentences).

## 4. Report

List what you checked per variant and surface, and put the screenshots' paths in your report. Note
problems that are out of scope in `docs/product/open-questions.md`. Spawn `ux-a11y-reviewer` and
`product-owner` on the screenshots and the diff for a second look.
