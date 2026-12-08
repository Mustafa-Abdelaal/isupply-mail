# ADR-0006: Mail and storage libraries for `mail-core`

- **Status:** Accepted (2026-12-08)
- **Date:** 2026-12-08
- **Deciders:** project owner (delegated to the agent, per the hands-off preference)
- **Related:** [ADR-0002](0002-technology-stack.md) · [ADR-0004](0004-on-device-mail-engine.md) · `docs/domain/`

## Context

`mail-core` needs IMAP, MIME parsing and building, SMTP, HTML sanitising, secure credential storage
and an on-device database with full-text search. Versions and release dates below come from
crates.io, checked 2026-12-08.

## Decision

| Need | Crate (version) | Why | Fallback |
|---|---|---|---|
| IMAP client | `async-imap` 0.12 (Tokio) | The most proven Rust IMAP client. Delta Chat's team maintains it and runs it in production. It has IDLE, CONDSTORE, MOVE, UID EXPUNGE and COMPRESS | `io-imap` 0.12 (pimalaya), which has QRESYNC but sits on an alpha `imap-codec` 2.0 |
| MIME parsing | `mail-parser` 1.0 (Stalwart) | Fast, lenient, handles legacy charsets; Stalwart mail server uses it | none needed |
| MIME building | `mail-builder` 2.0 (Stalwart) | Same family as the parser | none needed |
| SMTP | `lettre` 0.11 | The standard Rust SMTP client; active | `mail-send` (Stalwart) |
| HTML sanitising | `ammonia` 4 | The standard allowlist sanitiser. It is not a sandbox, so rendering still uses a sandboxed iframe with scripts off | none |
| Credentials | `keyring` 4 behind a `SecretStore` trait | macOS, iOS, Windows, Linux Secret Service | a small Android Keystore plugin for Android |
| Database | `rusqlite` 0.43 with `bundled` (FTS5 included) | Synchronous, simple, full-text search built in; runs on a blocking thread pool | `sqlx` |
| Async runtime | `tokio` | Required by `async-imap`'s Tokio mode, `lettre` and Tauri | none |

### Gaps we fill ourselves

- **QRESYNC** (faster resync, RFC 7162) and **SPECIAL-USE** roles (RFC 6154) aren't first-class in
  `async-imap`. Sync works without them: the folders and sync tickets use LIST attributes and UID
  comparison. A thin layer over raw commands can add QRESYNC later as an optimisation.
- **IMAP behind a trait.** `mail-core` wraps the IMAP client in its own trait, so swapping to `io-imap`
  only changes one module.

## Consequences

- Positive: mature, widely used crates with permissive licences (MIT or Apache-2.0).
- Trade-offs accepted: our own QRESYNC layer, and an Android credential plugin later.
- Revisit if: `async-imap` stalls (no release for 9 months), or `io-imap` reaches a stable `imap-codec` 2.0.
- Adding these crates is pre-approved for the tickets that need them. Any other new dependency needs a
  line in that commit's `Decisions:`, and the escalate list in `AGENTS.md` covers large or unusual ones.
