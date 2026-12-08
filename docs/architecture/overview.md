# Architecture overview (stack-independent)

Status: the logical architecture below holds for every stack. The concrete technologies are in
[ADR-0002](../decisions/0002-technology-stack.md) and the physical layout is at the end of this page.
Where the engine runs is decided in [ADR-0004](../decisions/0004-on-device-mail-engine.md).

## Constraints that shape everything

1. **Five targets first, one product**: Windows, macOS, Linux, Android, iOS. The web comes later.
2. **No sockets in browsers**: the web client needs a server-side **gateway** to reach IMAP/SMTP (or a
   JMAP server).
3. **No background sockets on mobile**: new-mail push needs a server component (**push relay**) that
   watches mailboxes or receives server events and sends APNs/FCM pushes.
4. **We control the domain**: zero-config comes from a central **provisioning** profile, not guessing.
5. **Email is hostile input**: sanitization and sandboxed rendering sit on the critical path.

## Logical components

```mermaid
flowchart LR
  subgraph Client["Client app (per platform)"]
    UI["UI layer\n(screens, l10n, RTL, a11y)"]
    Core["App core\n(accounts, sync engine, outbox,\nMIME, threading, search, state)"]
    Store["Local store\n(cache, index, outbox; encrypted at rest)"]
    Adapters["Platform adapters\n(secure storage, notifications,\nwebview/sandbox, files, background, mailto)"]
    UI --> Core --> Store
    Core --> Adapters
  end
  subgraph Backend["Backend (scope decided in ADR-0002)"]
    Prov["Provisioning/config service\n(servers, signatures, flags, min version)"]
    GW["Web gateway\n(IMAP/SMTP or JMAP for browsers)"]
    Push["Push relay\n(IDLE watchers or server hooks -> APNs/FCM)"]
  end
  Mail[("iSupply mail server\nIMAP + SMTP submission")]
  Core -- "IMAP/SMTP over TLS (native targets)" --> Mail
  Core -- "HTTPS/WebSocket (web)" --> GW --> Mail
  Push --> Mail
  Push -. "APNs / FCM" .-> Adapters
  Core -- "HTTPS (signed profile)" --> Prov
```

| Component | Responsibilities | Key rules |
|---|---|---|
| **UI layer** | Screens, navigation, l10n (ar/en), RTL, accessibility, theming | No protocol or business logic; talks to the core through state/view models |
| **App core** | Accounts, provisioning client, sync engine, outbox, MIME parse/compose, threading, search, sanitizer integration | Platform-neutral; the most heavily tested; passes the fixture conformance suite |
| **Local store** | Message metadata cache, bodies on demand, search index, outbox, drafts | Keyed by (account, mailbox, UIDVALIDITY, UID); migrations versioned; encrypted where the platform allows |
| **Platform adapters** | Secure storage, notifications, sandboxed HTML view, file save/share, background scheduling, `mailto:` | One interface, one implementation per platform; contract tests |
| **Provisioning service** | Serves the signed `@isupply.com.eg` profile: hosts, ports, auth method, signature templates, feature flags | Static and versioned; can start as a signed JSON file on HTTPS |
| **Web gateway** | Lets browsers use mail: holds IMAP/SMTP sessions server-side, or exposes JMAP | Crown jewels: credentials encrypted, strict session auth, rate limits, no content logging |
| **Push relay** | Watches the Inbox per device subscription and sends a content-free push ("new mail") | Holds tokens or credentials, so least privilege; payloads carry no message content |

## Key flows

- **Sign-in**: email → provisioning profile (fallback: discovery) → TLS connect → authenticate →
  credentials to secure storage → initial windowed sync → register push.
- **Sync**: IDLE on the Inbox (foreground) plus push wake-ups (background) → incremental sync
  (QRESYNC, or the UID-diff fallback) → store → UI updates.
- **Read**: metadata from the cache → body fetch with BODY.PEEK → MIME parse → sanitize → sandboxed
  render → remote content gated.
- **Send**: compose → outbox (durable) → SMTP submission → APPEND to Sent → flags on the source.

## Open architecture decisions (become ADRs)

1. ~~Sync placement.~~ Decided: on-device everywhere, plus a Rust server hosting the same engine for the web later ([ADR-0004](../decisions/0004-on-device-mail-engine.md)).
2. Push strategy: relay with IDLE watchers vs server plugin vs polling fallback. Still open (roadmap: owner push design ticket).
3. ~~Local storage and search engine.~~ Decided in [ADR-0006](../decisions/0006-mail-and-storage-libraries.md); encryption at rest per platform is part of the local-store ticket.
4. ~~Sanitizer library and rendering surface.~~ Decided in [ADR-0006](../decisions/0006-mail-and-storage-libraries.md) (sanitising in the engine) and [ADR-0002](../decisions/0002-technology-stack.md) (the OS webview).
5. Provisioning delivery and signing; admin features (revoke, wipe). Still open until IT answers ([it-questions.md](../product/it-questions.md)).

## Physical layout

From [ADR-0002](../decisions/0002-technology-stack.md). Rust-to-TypeScript types will use `ts-rs`
(ADR-0002 leaves the pick to the bootstrap ticket); i18n is `i18next` + `react-i18next`.

| Path | What | Tech |
|---|---|---|
| `crates/mail-core` | The mail engine: IMAP sync, MIME, sanitising, SQLite store, search, outbox, filters, junk. The "App core" and "Local store" above | Rust 2024 edition, Tokio, no UI or Tauri types in its public API |
| `apps/desktop/src-tauri` | The app shell: commands and events into `mail-core`, OS integration. The "Platform adapters" above | Tauri 2.13+ |
| `apps/desktop` (UI) | Every screen. The "UI layer" above | React, TypeScript, Vite, TanStack Query, i18n (English and Arabic, RTL) |

The web gateway and push relay boxes in the diagram are not built for v1. A web server hosting
`mail-core` is the planned web gateway.
