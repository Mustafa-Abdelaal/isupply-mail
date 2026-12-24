---
label: wayfinder:task
status: open
mode: hitl
category: tooling-meta
assignee:
blocked-by: [03-ci]
---
# Owner: check the first CI runs on GitHub

## Question

The workflows from [03-ci](03-ci.md) are tested only on Linux, without GitHub. Do they pass on GitHub,
including on Windows and macOS?

## Checklist for the owner

1. After `main` is pushed, open the Actions tab. Did the `CI` workflow pass?
2. Start the `Nightly` workflow by hand once. Did both the Windows and the macOS job pass?
3. Start `CI` again with no change. Did the Linux job finish in under 10 minutes (T03-AC3)?
4. How many included minutes did the Windows and macOS run use? Is a nightly run affordable?

Record the answers in the resolution. A failure becomes a new ticket naming the failed step.
