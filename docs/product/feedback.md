# Owner feedback log

Every opinion, request or complaint from the owner, in their words, dated, with what was done.
Rules distilled from it live in [owner-preferences.md](owner-preferences.md).

| Date | What the owner said | What we did |
|---|---|---|
| 2026-11-05 | "I really don't have a clear vision myself or want to go to a deep stack comparisons and stuff right now. Use the best tools/stacks available to you to build a mail app cross-every-platform including mobile that works with our domain @isupply.com.eg, my prefered backend is laravel and for frontend usually use React" | A Laravel-based stack was proposed on a branch that was later dropped. Domain corrected to `isupply.com.eg` (P-6) |
| 2026-11-05 | "For feature it's a normal email app that can send/receive email with inbox and outbound and filters and attachments and maybe spam filters. a usual mail app" | Filters and junk handling are in the v1 scope (P-3) |
| 2026-11-05 | "I want you to run hands-out from now on and use your best judgement to work on it until it's done" | Recorded as P-1 |
| 2026-12-08 | "let's build the app in rust" | Laravel dropped. Stack is a Rust engine, Tauri 2 and React ([ADR-0002](../decisions/0002-technology-stack.md)); P-2 |
| 2026-12-08 | "give us a fast desktop app for windows, linux and Mac" | Desktop first, then mobile; fast start-up and small installers are decision drivers (P-4) |
| 2026-12-08 | "make sure tests actually cover the specs and design and not just a yes-man for the implementation (tests are written first)" | Test-first pipeline with named acceptance criteria and traceability ([ADR-0005](../decisions/0005-main-only-ticket-workflow.md)); P-8 |
| 2026-12-08 | "ignore the branches as this is a solo project and make everything on main" | Main-only workflow, no branches or PRs (ADR-0005); P-7 |
| 2026-12-08 | "we can move it [web] down the road after desktop and mobile versions ship and running (but be planned ahead that it's coming later)" | Web version listed as out of scope for v1 and kept possible by the engine's API; P-11 |
| 2026-12-08 | "No [Mac], we'll have to find a way to develop them on ubuntu and github" | macOS and iOS built and tested on GitHub's macOS runners; P-10 |
| 2026-12-08 | "push everything done" | workboy lands each ticket and pushes `main` (`land_push = true` in `.workboy.toml`) |
| 2026-12-08 | "yes it's a private repo" | CI rations minutes: Linux on every push, Windows and macOS nightly only when `main` changed (roadmap ticket "Run the quality gate on GitHub…") |
