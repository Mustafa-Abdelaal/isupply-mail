# Owner preferences

The owner's taste and standing instructions, written as rules an agent can apply without asking. Each
rule cites where it came from. Add to it whenever the owner states a preference (record the words in
[feedback.md](feedback.md) first).

| # | Rule | Source |
|---|---|---|
| P-1 | **Hands-off by default.** Make routine technical and product calls yourself, record non-obvious ones (commit `Decisions:` line, ADR or plan), and ask only for big, general questions. | 2026-11-05: "run hands-off… if you have a really general/big question ask me but otherwise just pick what you think is best" |
| P-2 | **A Rust mail engine with a React UI** (Tauri 2). Laravel is dropped. Prefer mainstream, well-supported tooling. | 2026-12-08: "let's build the app in rust"; the owner knows React |
| P-3 | **A normal email app.** Familiar behavior from well-known clients (Thunderbird, Gmail, Outlook) beats novelty: inbox and sent, folders, filters, attachments, junk handling. When in doubt, do what Thunderbird does. | 2026-11-05: "a normal email app that can send/receive email with inbox and outbound and filters and attachments and maybe spam filters… use best apps used like thunderbird or others for examples and inspiration" |
| P-4 | **Every platform, including mobile**, from one product. Desktop (Windows, Linux, macOS) first, then Android and iOS. | 2026-11-05: "build a mail app cross-every-platform including mobile"; 2026-12-08: "a fast desktop app for windows, linux and Mac" |
| P-5 | **Best practices and the best available tools**, not shortcuts: tests, static analysis, current stable versions. | 2026-11-05: "implement … best practices and general best practices, use the best tools available" |
| P-6 | The staff domain is **`@isupply.com.eg`**. | 2026-11-05 |
| P-7 | **Everything on `main`.** No feature branches, issues or pull requests. This is a solo project. | 2026-12-08: "ignore the branches as this is a solo project and make everything on main" |
| P-8 | **Tests are written first, from the spec, and must catch real bugs.** A test that only agrees with the implementation is worthless. | 2026-12-08: "make sure tests actually cover the specs and design and not just a yes-man for the implementation (tests are written first)" |
| P-9 | **Toolchains are installed locally; services run in Docker.** | 2026-12-08 (decision recorded in [ADR-0002](../decisions/0002-technology-stack.md)) |
| P-10 | **The owner has no Mac.** macOS and iOS are built and tested through GitHub CI and TestFlight. | 2026-12-08: "No [Mac], we'll have to find a way to develop them on ubuntu and github" |
| P-11 | **A web version comes later**, after desktop and mobile ship and run. Plan for it now so it stays possible (the engine keeps no UI or Tauri types in its API). | 2026-12-08: "we can move it down the road after desktop and mobile versions ship and running (but be planned ahead that it's coming later)" |
