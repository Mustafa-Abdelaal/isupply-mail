---
label: wayfinder:task
status: open
mode: afk
category: design-decision
assignee:
blocked-by: [30-chart-desktop-app, 40-owner-release-accounts]
---
# Chart the desktop release: installers, signing and updates

## Question

Write the specs and tickets to ship installers for Windows, macOS and Linux with auto-update, using the
owner's answers from the release-accounts ticket.

## What to produce

Tickets for: Linux packages (AppImage and .deb, maybe .rpm); Windows installer; macOS .dmg with
signing and notarisation in CI; the Tauri updater with signed update manifests; a release workflow
driven by `/cut-release`; crash reporting without message content (requirement N-02). Wire them after
`39-desktop-audit`.
