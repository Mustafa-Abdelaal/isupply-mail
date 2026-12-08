# Open questions

Questions for the owner and staff that are not about the mail server. Questions for IT (hosting,
protocols, authentication, server control) are in [it-questions.md](it-questions.md). Once a question
is answered, move the answer into [requirements](requirements.md) or an ADR, and strike the line
through here.

## Answered

1. ~~Which technology stack?~~ Rust mail engine, Tauri 2 and React ([ADR-0002](../decisions/0002-technology-stack.md)).
2. ~~Is a backend needed?~~ Not for v1: the engine runs on each device ([ADR-0004](../decisions/0004-on-device-mail-engine.md)). A push service is still open, see the [roadmap](../wayfinder/v1/map.md).
3. ~~What is the team's expertise?~~ The owner knows React and works on Ubuntu with no Mac; agents write most of the code ([ADR-0002](../decisions/0002-technology-stack.md)).

## Users and rollout

4. How many staff, and what is the platform split (Android vs iPhone, Windows vs Mac vs Linux)?
5. Are devices company-managed (MDM), personal (BYOD) or mixed? This drives the distribution channel
   (App Store and Play vs MDM vs direct download) and admin features.
6. Which languages: Arabic and English only? Which Arabic digit style in the UI?
7. Do shared mailboxes or delegated access exist today (sales@, accounts@)?
8. Must anything be retained or archived for compliance (legal hold, minimum retention)?

## Product scope

9. Is calendar or contacts in scope beyond showing invites?
10. Should central signatures be enforced or only suggested? Who maintains them?
11. Is there a hard deadline or a pilot group?

## Operations and budget

12. Who owns the Apple and Google developer accounts and the code-signing certificates?
13. Who maintains the app long-term, and who is on call if staff mail breaks?
