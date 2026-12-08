---
label: wayfinder:grilling
status: open
mode: hitl
category: design-decision
assignee:
blocked-by: [50-research-mobile]
---
# Owner: how phones learn about new mail

## Question

Phones don't keep mail connections open in the background, so alerts need something on a server. The
options are: (a) a small iSupply server that watches each mailbox (it then holds staff passwords or
tokens); (b) the mail server notifies us directly (needs IT, see question 15 in
`docs/product/it-questions.md`); (c) no background alerts, only while the app is open. Decide with the
owner.
