# ADR-0004: The mail engine runs on each device

- **Status:** Accepted (2026-12-08)
- **Date:** 2026-12-08
- **Deciders:** project owner
- **Related:** [ADR-0002](0002-technology-stack.md) · [architecture](../architecture/overview.md) · [roadmap](../wayfinder/v1/map.md) · requirements R-01, R-08, R-15, N-01, N-03, N-04

## Context

An email client either talks to the mail server itself (like Thunderbird or Outlook) or shows mail
that a company server fetched for it (like the Gmail website). The owner wants a fast desktop app
first, then phones, with a web version later. The mail host for `@isupply.com.eg` is still unknown
(`docs/product/it-questions.md`).

## Options considered

### Option A: on the device (Thunderbird-style)

A Rust library, `mail-core`, does IMAP sync, MIME, the local SQLite store, search and the outbox
inside each app.

- Pros:
  - Mail opens from the local store in milliseconds and works offline.
  - Passwords stay in each person's OS secure storage and never reach an iSupply server.
  - No hosting is needed to ship the desktop app.
- Cons:
  - Each device syncs on its own, so a new laptop downloads headers again.
  - Phones still need a server for background alerts.
  - The web version needs a server later.

### Option B: on a company server (Gmail-style)

A server syncs every mailbox into one database. Every app is a thin client.

- Pros:
  - One sync implementation.
  - Web and phone alerts come naturally.
- Cons:
  - The server holds every staff password: the most sensitive store the company would have.
  - Hosting and on-call are needed before anyone can use the app.
  - Offline needs a second cache anyway.
  - Every sign-in comes from one IP address, which brute-force protection may block.

## Decision

We choose **Option A**. It gives the best experience on the platforms that ship first (desktop, then
phones), keeps passwords off servers, and needs no hosting to start.

To keep the later server cheap, `mail-core` has no UI or Tauri types in its public API and its async
code is `Send`. A future server (likely Rust with axum) can then host the same library for the web
version and for phone alerts.

## Consequences

- Positive: speed, offline use and password custody, and phase 1 is pure Rust with no server.
- Trade-offs accepted:
  - Each device downloads its own copy.
  - Phone alerts need a server decision before mobile ships (roadmap ticket "Owner: how phones learn about new mail").
- Revisit if:
  - IT forbids storing mail on devices.
  - Staff mostly use the web version.
  - The phone-alert server ends up holding credentials for every mailbox anyway (then option B's main cost is already paid).
