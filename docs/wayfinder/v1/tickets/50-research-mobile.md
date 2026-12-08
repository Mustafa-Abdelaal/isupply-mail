---
label: wayfinder:research
status: open
mode: afk
category: design-decision
assignee:
blocked-by: [21-engine-api]
---
# Research: Tauri on phones or React Native with the Rust engine

## Question

Which way should Android and iOS go: the same Tauri app on mobile, or React Native screens calling
`mail-core` through UniFFI? Decide with evidence and record an ADR.

## What to produce

- A rough Android build of the existing UI under Tauri mobile, run in the emulator, with notes on what broke.
- Push notification options for each approach (FCM, APNs), and their maintenance state.
- How each approach is tested in CI (Android emulator on Linux, iOS simulator on macOS runners).
- The owner develops on Ubuntu with no Mac: iOS work happens on GitHub macOS runners and TestFlight.
- An ADR with the decision.
