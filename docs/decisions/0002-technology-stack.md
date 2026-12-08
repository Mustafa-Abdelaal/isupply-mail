# ADR-0002: Technology stack

- **Status:** Accepted (2026-12-08)
- **Date:** 2026-12-08
- **Deciders:** project owner
- **Decision:** Rust mail engine (`mail-core`) + Tauri 2 app shell + one React/TypeScript UI, for desktop (Windows, macOS, Linux) first and then Android and iOS. Web comes later, through a Rust server hosting the same engine.
- **Related:** [ADR-0004](0004-on-device-mail-engine.md) (where the engine runs) · [ADR-0006](0006-mail-and-storage-libraries.md) (libraries) · [requirements](../product/requirements.md) · [roadmap](../wayfinder/v1/map.md)

## Context

The owner wants a fast desktop app for Windows, macOS and Linux, then Android and iOS. A web version
comes after both ship. This is the owner's first Rust project, and agents write most of the code. The
owner knows React and develops only on Ubuntu, with no Mac.

An earlier proposal on branch `feat/2-mvp-mail-client` (Laravel server plus React) was dropped
unmerged when the owner chose Rust.

Two facts shape the UI choice:
- Most email is HTML, so the app must show web content safely. That needs a browser engine (a
  webview).
- Browsers can't open IMAP or SMTP connections, and phones don't keep them open in the background.

## Decision drivers

| # | Driver | Weight |
|---|---|---|
| D1 | Shows HTML email safely and faithfully on every platform | 5 |
| D2 | One codebase and UI across desktop and mobile | 5 |
| D3 | Mature mail libraries (IMAP extensions, MIME, sanitising) | 5 |
| D4 | Fast and light: start-up, memory, installer size | 4 |
| D5 | The owner can follow the UI code (React) | 4 |
| D6 | Agent-friendly: strict compiler, fast tests, good docs | 4 |
| D7 | Buildable and testable from Ubuntu plus GitHub CI | 4 |

## Options considered

| Option | What it is | Verdict |
|---|---|---|
| **A. Tauri 2 + React** | Rust core; UI in the OS webview (WebView2, WKWebView, WebKitGTK); desktop and mobile | **Chosen** |
| B. Dioxus | React-like UI written in Rust; desktop and mobile | Younger mobile story; the owner would learn Rust UI on top of Rust |
| C. Slint, egui, Iced | Rust toolkits that draw their own widgets | Can't show HTML email (fails D1) |
| D. Electron + React | Node and Chromium per app | Not Rust; 100+ MB installers and heavy memory (fails D4) |
| E. Native UIs + Rust core (UniFFI) | SwiftUI, Jetpack Compose, WinUI and so on | Best native feel, but four UIs in four languages (fails D2) |

## Decision

**Option A.** Layout:

| Path | What | Tech |
|---|---|---|
| `crates/mail-core` | The mail engine: IMAP sync, MIME, sanitising, SQLite store, search, outbox, filters, junk | Rust 2024 edition, Tokio, no UI or Tauri types in its public API |
| `apps/desktop/src-tauri` | The app shell: commands and events into `mail-core`, OS integration | Tauri 2.13+ |
| `apps/desktop` (UI) | Every screen | React, TypeScript, Vite, TanStack Query, i18n (English and Arabic, RTL) |

- Tooling: a Cargo workspace and a pnpm workspace. The Rust toolchain is pinned in
  `rust-toolchain.toml`, Node in `.nvmrc`.
- Rust checks: `cargo fmt`, `cargo clippy -D warnings`, `cargo nextest`.
- UI checks: ESLint, Prettier, `tsc -b`, Vitest.
- Rust-to-TypeScript types are generated (tauri-specta or ts-rs, picked in the bootstrap ticket).
- Tests by tier:
  - Rust unit and integration tests against GreenMail (`scripts/dev-mail`).
  - The fixture conformance suite.
  - Vitest and Testing Library for components.
  - Playwright for the UI in a browser with a mocked bridge.
  - WebdriverIO with the Tauri service for desktop end-to-end tests on Linux, Windows and macOS.
  - `cargo-mutants` and Stryker for mutation testing.
- Mobile: Tauri 2 on Android and iOS is the starting assumption. The mobile research ticket decides
  whether it holds or React Native with a UniFFI-bound `mail-core` replaces it. Tauri mobile's weak
  spots are remote push (community plugins only), iOS background limits and end-to-end tooling.
- macOS and iOS are built, signed and tested on GitHub Actions macOS runners. A rented cloud Mac is
  used only for occasional interactive debugging.
- Local development: toolchains installed directly (rustup, Node, the Tauri Linux libraries).
  Services (GreenMail now, a database later) run in Docker.

## Consequences

- Positive:
  - Small installers and low memory.
  - One UI codebase in the language the owner knows.
  - The engine is in Rust, which suits hostile input.
  - The same engine can later back a web server.
- Trade-offs accepted:
  - The webview differs per OS (WebKitGTK on Linux is the weakest), so UI end-to-end tests run on all three desktops in CI.
  - Mobile maturity is the main risk and is investigated before mobile work starts.
  - Rust compiles are slow and use a lot of memory, so a shared `CARGO_TARGET_DIR` is kept across workboy runs.
- Revisit if:
  - The mobile research shows Tauri mobile can't deliver push and background sync acceptably.
  - WebKitGTK can't render mail acceptably on Linux.
