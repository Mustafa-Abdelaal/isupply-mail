---
label: wayfinder:task
status: open
mode: hitl
category: other
assignee:
blocked-by: []
---
# Owner: decide on signing certificates and where installers live

## Question

Desktop installers need decisions only the owner can make, and some cost money.

## Checklist for the owner

1. Apple Developer Program ($99 a year): needed to sign and notarise the macOS app (and later iOS). Yes or no?
2. Windows signing: none for an internal pilot (SmartScreen warns once), or a certificate or cloud signing service (price varies). Which?
3. Is the GitHub repository private? Private repos pay for macOS CI minutes beyond the free allowance.
4. Where should installers and auto-updates be served from (GitHub Releases is the default)?

Record the answers in the resolution; secrets go to GitHub Actions secrets, never to the repo.
