---
label: wayfinder:task
status: open
mode: afk
category: auth-permissions
assignee:
blocked-by: [02-test-harness]
may-edit: [Cargo.lock]
---
# Sign in with an address and password, and keep the password safe

## Question

Turn an email address and password into a working, saved account with no other settings.

## Acceptance criteria

- T13-AC1: A built-in provisioning profile maps the company domain to IMAP and SMTP settings. Until IT answers (`docs/product/it-questions.md`), the profile holds `example.com` placeholders and tests use the test mail server's profile.
- T13-AC2: Addresses outside the allowed domains are refused with a plain message.
- T13-AC3: Sign-in tests the IMAP login once and tells apart: wrong password, server unreachable, TLS certificate problem, too many attempts. Each has a plain-language message key (English and Arabic).
- T13-AC4: The password goes to the OS secure store (Keychain, Credential Manager, Secret Service) through one `SecretStore` interface with a fake for tests. It never appears in logs, errors, the database or crash reports (test greps captured logs).
- T13-AC5: Plain-text connections are refused except to `127.0.0.1` in test builds.
- T13-AC6: When the server later rejects the saved password, the account goes to a "needs password" state instead of retrying in a loop.

## Notes

`security-reviewer` reviews this ticket. OAuth sign-in (if IT says Microsoft 365 or Google) is a later ticket; keep an `AuthMethod` enum with only `Password` for now.
