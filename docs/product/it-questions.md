# Questions for IT about the `@isupply.com.eg` mail server

> **Read this first.** We're building iSupply Mail, an app where staff type their work address and
> password and get their mailbox with no settings to fill in. To do that, the app has to know how
> the company mail server works. Until IT answers, we build and test against a stand-in server and
> the placeholder values in the last column, so nothing here blocks development.

## How the app talks to the mail server

Each staff member's app (on their laptop, and later their phone) connects **directly** to the mail
server, the way Outlook or Thunderbird do. It uses IMAP to read mail and SMTP to send it. There's no
iSupply server in the middle for the desktop app, so staff passwords stay on their own devices.

## The questions

Questions marked **must** change how the app is built. The others tune settings.

### Where the mail lives

| # | Question | Why we ask | Until answered we assume |
|---|---|---|---|
| 1 | **must**: Who hosts `@isupply.com.eg` mail: cPanel or shared hosting, Microsoft 365, Google Workspace, Zoho, or our own server? | Microsoft 365 and Google don't accept plain passwords from apps. They need a "sign in with Microsoft/Google" step and an app registration in our tenant | A standard IMAP/SMTP host that accepts passwords (like cPanel) |
| 2 | **must**: What are the IMAP and SMTP server names, ports and encryption? | These become the app's built-in settings | IMAP `mail.example.com:993` (TLS), SMTP `mail.example.com:465` (TLS) |
| 3 | Is the username the full address (`name@isupply.com.eg`) or only the part before `@`? | The app fills it in for the user | The full address |
| 4 | Can you publish the standard "autoconfig" record for the domain (`autoconfig.isupply.com.eg`)? | Lets IT change servers later without an app update, and helps Thunderbird and phones too | Settings are built into the app |

### Signing in

| # | Question | Why we ask | Until answered we assume |
|---|---|---|---|
| 5 | **must**: How do staff sign in today: password only, app passwords, two-factor, or a company login (Microsoft or Google)? | Decides the sign-in screen | Address and password |
| 6 | Is there brute-force protection (cPHulk, fail2ban or similar)? Will many sign-ins from **one office IP address** get that address blocked? | Everyone in the office shares one public IP, and each app keeps its own connection open | Protection exists, and it allows a whole office on one IP |
| 7 | How many connections may one mailbox have open at the same time? And one IP address? | The app keeps up to 2 connections per device, and a person may have a laptop and a phone | At least 4 per mailbox |

### How the mailbox behaves

| # | Question | Why we ask | Until answered we assume |
|---|---|---|---|
| 8 | When someone sends mail, does the server put a copy in **Sent** by itself? | If it doesn't, the app must save the copy, or Sent stays empty. If it does and the app also saves one, Sent gets duplicates | It doesn't, so the app saves the copy |
| 9 | What are the folders called (Sent, Trash, Junk, Archive)? Are any in Arabic or custom-named? Does the server label them as "the Sent folder" and so on? | So the right folder shows as Sent or Trash | English names, labelled by the server |
| 10 | Does the server filter spam? Which header does it add (for example `X-Spam-Flag` or `X-Spam-Status`)? | The app uses that verdict for its Junk folder | SpamAssassin-style headers |
| 11 | Are server-side mail rules available (Sieve or ManageSieve)? | Rules would then work even when the app is closed | Not available; rules run in the app |
| 12 | Typical and largest mailbox size, in messages and in GB, and the quota per person | Sets how much the app downloads on first sign-in | Up to 100,000 messages and 10 GB |
| 13 | Do shared mailboxes (`sales@`, `accounts@`) exist? How do staff open them today? | Later feature | None in the first version |

### Testing, phones and policy

| # | Question | Why we ask | Until answered we assume |
|---|---|---|---|
| 14 | **must**: Can IT create **one or two test mailboxes** (not a real person's) for us to try the app against the real server? | The only safe way to test against the real server | Testing uses a local stand-in server only |
| 15 | Can the mail server notify another server when new mail arrives (for example Dovecot `push_notification`)? | Phones can't keep a mail connection open in the background, so new-mail alerts on phones need this or a small iSupply server that watches mailboxes | Decided later, before the phone version |
| 16 | Is there a standard company email signature? Who maintains it, and must everyone use it? | The app can fill it in automatically | A simple editable signature |
| 17 | Any rules on keeping or deleting mail (retention, legal hold)? Any rule against storing mail on personal devices? | The app keeps a copy of mail on the device so it works offline | No restrictions |
| 18 | Are staff devices company-managed (MDM, mobile device management) or personal? Roughly how many people use Windows, Mac, Linux, Android and iPhone? | Decides how we hand out the app and which platform comes first | Mixed devices |

## Where the answers go

Send the answers to the project owner. Each answer becomes a setting in the app or a design note in
`docs/decisions/`. The placeholders live in the app's settings file and in the test setup, so a
real answer only changes a setting, except where a **must** question changes the design.
