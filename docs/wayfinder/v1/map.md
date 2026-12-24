---
label: wayfinder:map
---
# iSupply Mail v1: desktop and mobile

Local-markdown tracker. Tickets are files in `tickets/`. Their frontmatter holds `label`, `status`
(open or closed), `mode` (afk or hitl), `category` (the work kind used to route models), `assignee`
(the claim), `blocked-by` and, optionally, `may-edit` (protected paths the owner pre-approved for that
ticket). A resolution is a `## Resolution` section appended to the ticket.

## Destination

Staff install iSupply Mail on Windows, macOS, Linux, Android and iOS, sign in with only their
`@isupply.com.eg` address and password, and use it every day: read safely, search, organise, write
and send with attachments, filters, junk handling and new-mail alerts. It's built test-first in Rust
(mail engine), Tauri 2 and React, and checked on GitHub CI for the platforms the owner can't run
locally.

## Notes

- **This map carries execution**, overriding wayfinder's plan-only default. AFK tickets are built
  unattended by `workboy queue`, one at a time, each landing as one commit on `main`. HITL tickets wait
  for the owner. The queue skips them and takes the next open, unblocked AFK ticket.
- **Decisions already made while charting (2026-12-08):**
  - The stack: [ADR-0002](../../decisions/0002-technology-stack.md).
  - The mail engine runs on each device: [ADR-0004](../../decisions/0004-on-device-mail-engine.md).
  - Main-only, ticket-driven work: [ADR-0005](../../decisions/0005-main-only-ticket-workflow.md).
  - The Rust libraries: [ADR-0006](../../decisions/0006-mail-and-storage-libraries.md).
- **Tests come first, from the ticket.** Each build ticket's acceptance criteria (`T<nn>-AC<n>`) are
  the test source. workboy's write-tests stage writes failing tests named after those IDs before any
  code exists. The implement stage may not change them; if it thinks a test is wrong, it parks the
  run. `scripts/agent/trace_acs.py` fails when a closed ticket's criterion has no test.
- **Read before any ticket:** `AGENTS.md`, the `docs/domain/` page for the area, and
  `docs/security/threat-model.md` for anything touching mail content, credentials, network or storage.
- **Placeholders until IT answers** (`docs/product/it-questions.md`): the `example.com` domain, the
  local test mail server (`scripts/dev-mail`), and settings kept in one provisioning profile.
- **Platforms:** the owner works on Ubuntu with no Mac. Linux is tested locally and in CI, Windows in
  CI, and macOS and iOS only on GitHub's macOS runners.
- **Chart tickets** (the "Chart …" titles) write the next phase's specs and tickets. They need Opus,
  follow `/spec` and this map's format, and end with a `product-owner` review.
- **Kept ready for later:** `crates/mail-core` has no UI or Tauri types in its API, so a web server
  can host it later (see Out of scope).

## Route at a glance

This section isn't standard wayfinder. It's for the owner. Open tickets are the files in `tickets/`.

| Phase | Tickets | Who |
|---|---|---|
| 0. Foundation | Bootstrap the workspace, the test harness, CI | workboy |
| 1. Mail engine | Parsing, HTML safety, local store, sign-in, folders, sync, new-mail watching, actions, sending, threading, filters and junk, the engine interface, the engine audit | workboy |
| 2. Desktop app | Chart the desktop app, which then writes its own build tickets and audit | workboy |
| 3. Desktop release | Owner: signing and hosting decisions; chart the release | owner, then workboy |
| 4. Mobile | Research Tauri mobile or React Native; owner: push design; chart mobile | workboy, owner, workboy |
| 5. Real mail server | Owner: IT's answers; chart the switch | owner, then workboy |

## Decisions so far

<!-- one line per closed ticket: a link to the ticket file with its title as the link text, then a one-line gist -->

- [Bootstrap the Rust, Tauri and React workspace and wire the scripts](tickets/01-bootstrap-workspace.md): the empty app builds and every script checks it; ts-rs for generated types, i18next for translations.
- [Build the test harness: fixtures, test mail server, UI, desktop E2E and mutation testing](tickets/02-test-harness.md): every later ticket has a place for its tests, and `scripts/check` enforces criterion traceability.
- [Run the quality gate on GitHub for Linux, Windows and macOS](tickets/03-ci.md): Linux runs the full gate on each push, Windows and macOS nightly when `main` changed; no GitHub run has been seen yet.
- [Parse messages and pass the fixture conformance suite](tickets/10-mime-parsing.md): `mail-core` parses every fixture as expected and never fails on a message; extra text blocks are listed as attachments, and a first HTML risk report exists.


## Not yet specified

- Test harness cleanup: move `tauri-plugin-wdio-webdriver` to a stable 2.x when released, and drop the two test files from `.prettierignore` once they may be edited.
- Pilot rollout: who tries it first, and how they get it (direct download, MDM or stores). Depends on IT question 18.
- Crash reporting and health metrics without message content (requirement N-11). Likely part of the desktop release chart.
- Screen-reader checks on each operating system, beyond automated accessibility tests.
- Performance at 100,000 messages in the real app, beyond the engine benchmarks.
- HTML risk report speed: one tag with very many attributes costs quadratic time, which the 1 MiB text limit bounds but does not remove.
- A fixture for a blank body part followed by the real message. The reference script would have to agree on the result first.

## Out of scope

- **The web version.** It's planned for after desktop and mobile ship, as its own map. It needs a
  server (likely Rust with axum) hosting `mail-core`, because browsers can't speak IMAP or SMTP.
- Shared mailboxes, calendar and contacts beyond showing invites, S/MIME and PGP (requirements R-16 to R-22).
