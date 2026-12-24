//! What `mail_core::mime::parse` makes of messages the corpus does not cover
//! (docs/wayfinder/v1/tickets/10-mime-parsing.md, rules in docs/domain/mime.md).

use std::path::PathBuf;

use mail_core::mime::{Address, BodyKind, Message, parse};

fn address(name: &str, address: &str) -> Address {
    Address {
        name: name.to_string(),
        address: address.to_string(),
    }
}

/// A message written with `\n` line ends, sent to the parser with CRLF.
fn parse_lines(text: &str) -> Message {
    parse(text.replace('\n', "\r\n").as_bytes())
}

/// `headers` (each line ending in `\n`), a blank line, then `body` as raw bytes.
fn parse_with_body(headers: &str, body: &[u8]) -> Message {
    let mut raw = headers.replace('\n', "\r\n").into_bytes();
    raw.extend_from_slice(b"\r\n");
    raw.extend_from_slice(body);
    parse(&raw)
}

fn text_of(message: &Message) -> &str {
    message.body.text.as_deref().unwrap_or_default().trim_end()
}

fn filenames(message: &Message) -> Vec<&str> {
    message
        .attachments
        .iter()
        .map(|a| a.filename.as_deref().unwrap_or_default())
        .collect()
}

// T10-AC1
#[test]
fn t10_ac1_a_message_with_every_field_fills_the_whole_summary() {
    let message = parse_lines(
        r#"From: "Nabil, Karim" <Karim.Nabil@Isupply.TEST>
To: Team: Sara Hassan <sara@isupply.test>, omar@isupply.test;
Cc: Mona Adel <mona@isupply.test>
Subject: RE: [sales] Fwd: Quarterly plan
Date: Tue, 03 Mar 2026 01:30:00 +0300
Message-ID: <c@isupply.test>
In-Reply-To: <b@isupply.test>
References: <a@isupply.test>
 <b@isupply.test>
MIME-Version: 1.0
Content-Type: multipart/mixed; boundary="mix"

--mix
Content-Type: multipart/related; boundary="rel"

--rel
Content-Type: multipart/alternative; boundary="alt"

--alt
Content-Type: text/plain; charset=UTF-8

The plan in plain text.
--alt
Content-Type: text/html; charset=UTF-8

<p>The plan in <b>HTML</b> <img src="cid:chart@isupply.test"></p>
--alt
Content-Type: text/calendar; charset=UTF-8; method=REPLY

BEGIN:VCALENDAR
METHOD:REPLY
BEGIN:VEVENT
SUMMARY:Planning
END:VEVENT
END:VCALENDAR
--alt--
--rel
Content-Type: image/png; name="chart.png"
Content-ID: <chart@isupply.test>
Content-Disposition: inline; filename="chart.png"
Content-Transfer-Encoding: base64

iVBORw0KGgo=
--rel--
--mix
Content-Type: application/pdf
Content-Disposition: attachment; filename="plan.pdf"
Content-Transfer-Encoding: base64

JVBERi0xLjQK
--mix
Content-Type: message/rfc822
Content-Disposition: attachment; filename="inner.eml"

From: desk@example.com
Subject: Inner plan
Content-Type: text/plain

Inner body that stays inside the attached message.
--mix--
"#,
    );

    assert_eq!(
        message.subject.as_deref(),
        Some("RE: [sales] Fwd: Quarterly plan")
    );
    assert_eq!(message.normalized_subject, "Quarterly plan");
    assert_eq!(message.date.as_deref(), Some("2026-03-02T22:30:00+00:00"));
    assert_eq!(message.message_id.as_deref(), Some("<c@isupply.test>"));
    assert_eq!(message.in_reply_to.as_deref(), Some("<b@isupply.test>"));
    assert_eq!(message.references, ["<a@isupply.test>", "<b@isupply.test>"]);
    assert_eq!(
        message.from,
        [address("Nabil, Karim", "karim.nabil@isupply.test")]
    );
    assert_eq!(
        message.to,
        [
            address("Sara Hassan", "sara@isupply.test"),
            address("", "omar@isupply.test")
        ]
    );
    assert_eq!(message.cc, [address("Mona Adel", "mona@isupply.test")]);
    assert_eq!(message.body.preferred, Some(BodyKind::Html));
    assert_eq!(text_of(&message), "The plan in plain text.");
    let html = message.body.html.as_deref().expect("html body");
    assert!(html.contains("<b>HTML</b>"), "{html}");

    assert_eq!(filenames(&message), ["plan.pdf", "inner.eml"]);
    assert_eq!(message.attachments[0].content_type, "application/pdf");
    assert_eq!(message.attachments[0].size, 9);
    assert_eq!(message.attachments[1].content_type, "message/rfc822");

    let inline: Vec<(&str, &str)> = message
        .inline_parts
        .iter()
        .map(|p| (p.content_id.as_str(), p.content_type.as_str()))
        .collect();
    assert_eq!(inline, [("chart@isupply.test", "image/png")]);

    assert_eq!(message.attached_messages.len(), 1);
    assert_eq!(
        message.attached_messages[0].subject.as_deref(),
        Some("Inner plan")
    );

    let calendar = message.calendar.expect("calendar invite");
    assert_eq!(calendar.method.as_deref(), Some("REPLY"));
    assert_eq!(calendar.summary.as_deref(), Some("Planning"));
}

// T10-AC1
#[test]
fn t10_ac1_absent_headers_and_parts_stay_empty() {
    let message = parse_lines("X-Test: 1\n\nJust text.\n");
    assert_eq!(message.subject, None);
    assert_eq!(message.normalized_subject, "");
    assert_eq!(message.date, None);
    assert_eq!(message.message_id, None);
    assert_eq!(message.in_reply_to, None);
    assert!(message.references.is_empty());
    assert!(message.from.is_empty() && message.to.is_empty() && message.cc.is_empty());
    assert_eq!(message.body.preferred, Some(BodyKind::Text));
    assert_eq!(text_of(&message), "Just text.");
    assert_eq!(message.body.html, None, "no HTML may be made up from text");
    assert!(message.attachments.is_empty());
    assert!(message.inline_parts.is_empty());
    assert!(message.attached_messages.is_empty());
    assert_eq!(message.calendar, None);
}

// T10-AC1
#[test]
fn t10_ac1_an_html_only_message_has_no_made_up_text_body() {
    let message = parse_lines("Content-Type: text/html\n\n<p>Only HTML</p>\n");
    assert_eq!(message.body.preferred, Some(BodyKind::Html));
    assert_eq!(message.body.text, None);
    assert!(
        message
            .body
            .html
            .is_some_and(|h| h.contains("<p>Only HTML</p>"))
    );
}

// T10-AC1
#[test]
fn t10_ac1_the_first_of_a_repeated_header_wins_and_a_bad_date_is_absent() {
    let message = parse_lines(
        "From: first@isupply.test\nFrom: second@isupply.test\nSubject: First\nSubject: Second\n\
         Date: sometime next week\n\nbody\n",
    );
    assert_eq!(message.subject.as_deref(), Some("First"));
    assert_eq!(message.from, [address("", "first@isupply.test")]);
    assert_eq!(message.date, None);
}

// T10-AC3
#[test]
fn t10_ac3_adjacent_encoded_words_join_and_spaces_next_to_plain_text_stay() {
    let message = parse_lines(
        "From: =?UTF-8?Q?Mo?= =?UTF-8?Q?na?= Adel <mona@isupply.test>\n\
         Subject: =?UTF-8?Q?Hel?=\n =?UTF-8?Q?lo?= world =?UTF-8?B?4pyT?=\n\nbody\n",
    );
    assert_eq!(message.subject.as_deref(), Some("Hello world \u{2713}"));
    assert_eq!(message.from, [address("Mona Adel", "mona@isupply.test")]);
}

// T10-AC3
#[test]
fn t10_ac3_arabic_legacy_charsets_decode_in_subjects_and_bodies() {
    // "مرحبا" in each charset, as Q and B words, 8bit bytes, quoted-printable and base64.
    let cases: [(&str, &str, &str, &[u8]); 4] = [
        (
            "windows-1256",
            "=E3=D1=CD=C8=C7",
            "49HNyMc=",
            b"\xE3\xD1\xCD\xC8\xC7",
        ),
        (
            "cp1256",
            "=E3=D1=CD=C8=C7",
            "49HNyMc=",
            b"\xE3\xD1\xCD\xC8\xC7",
        ),
        (
            "x-cp1256",
            "=E3=D1=CD=C8=C7",
            "49HNyMc=",
            b"\xE3\xD1\xCD\xC8\xC7",
        ),
        (
            "iso-8859-6",
            "=E5=D1=CD=C8=C7",
            "5dHNyMc=",
            b"\xE5\xD1\xCD\xC8\xC7",
        ),
    ];
    let hello = "\u{645}\u{631}\u{62d}\u{628}\u{627}";
    for (charset, quoted, base64, bytes) in cases {
        let bodies: [(&str, &[u8]); 3] = [
            ("8bit", bytes),
            ("quoted-printable", quoted.as_bytes()),
            ("base64", base64.as_bytes()),
        ];
        for (encoding, body) in bodies {
            let headers = format!(
                "Subject: =?{charset}?Q?{quoted}?= =?{charset}?B?{base64}?=\n\
                 Content-Type: text/plain; charset={charset}\n\
                 Content-Transfer-Encoding: {encoding}\n"
            );
            let message = parse_with_body(&headers, body);
            assert_eq!(
                message.subject,
                Some(format!("{hello}{hello}")),
                "{charset} subject"
            );
            assert_eq!(text_of(&message), hello, "{charset} {encoding} body");
        }
    }
}

// T10-AC3
#[test]
fn t10_ac3_iso_8859_1_is_read_as_windows_1252() {
    let message = parse_with_body(
        "Content-Type: text/plain; charset=iso-8859-1\nContent-Transfer-Encoding: 8bit\n",
        b"\x93caf\xE9\x94",
    );
    assert_eq!(text_of(&message), "\u{201c}caf\u{e9}\u{201d}");
}

// T10-AC3
#[test]
fn t10_ac3_an_unknown_charset_falls_back_instead_of_losing_the_text() {
    let message = parse_with_body(
        "Subject: still here\nContent-Type: text/plain; charset=x-no-such-charset\n\
         Content-Transfer-Encoding: 8bit\n",
        "Order 12 \u{2713} \u{62a}\u{645}".as_bytes(),
    );
    assert_eq!(message.subject.as_deref(), Some("still here"));
    assert_eq!(text_of(&message), "Order 12 \u{2713} \u{62a}\u{645}");
}

// T10-AC3
#[test]
fn t10_ac3_rfc2231_filenames_decode_across_charsets_and_continuations() {
    let cases = [
        // A legacy charset in the extended form.
        (
            "Content-Disposition: attachment; filename*=windows-1256''%E3%D1%CD%C8%C7.pdf",
            "\u{645}\u{631}\u{62d}\u{628}\u{627}.pdf",
        ),
        // A continuation that splits one UTF-8 character between two pieces.
        (
            "Content-Disposition: attachment;\n filename*0*=UTF-8''%D9%85%D8;\n \
             filename*1*=%B1%D8%AD%D8%A8%D8%A7.pdf",
            "\u{645}\u{631}\u{62d}\u{628}\u{627}.pdf",
        ),
        // Plain continuations without a charset.
        (
            "Content-Disposition: attachment;\n filename*0=\"quarterly-\";\n \
             filename*1=\"report.pdf\"",
            "quarterly-report.pdf",
        ),
        // An encoded word in the Content-Type name, with no disposition.
        (
            "X-Name-Only: 1\nContent-Type: application/pdf; \
             name=\"=?windows-1256?B?49HNyMcucGRm?=\"",
            "\u{645}\u{631}\u{62d}\u{628}\u{627}.pdf",
        ),
    ];
    for (header, want) in cases {
        let content_type = if header.contains("Content-Type:") {
            ""
        } else {
            "Content-Type: application/pdf\n"
        };
        let message = parse_lines(&format!(
            "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/plain\n\n\
             See attached.\n--b\n{content_type}{header}\n\npdf\n--b--\n"
        ));
        assert_eq!(filenames(&message), [want], "{header}");
    }
}

// T10-AC3
#[test]
fn t10_ac3_a_broken_part_does_not_take_the_other_parts_with_it() {
    let broken_parts = [
        // Base64 that is not base64.
        "Content-Type: application/pdf\nContent-Transfer-Encoding: base64\n\
         Content-Disposition: attachment; filename=\"bad.pdf\"\n\n!!!! not % base64 ====\n",
        // A transfer encoding nobody knows.
        "Content-Type: application/pdf\nContent-Transfer-Encoding: x-nonsense\n\
         Content-Disposition: attachment; filename=\"bad.pdf\"\n\nwhatever\n",
        // A nested multipart that is never closed.
        "Content-Type: multipart/mixed; boundary=inner\n\n--inner\nContent-Type: text/plain\n\n\
         never closed\n",
        // A multipart without a boundary.
        "Content-Type: multipart/mixed\n\nlost\n",
        // Headers that are garbage.
        "Content-Type: ;;;///\nContent-Disposition: ;=\"\n\ngarbage\n",
    ];
    for broken in broken_parts {
        let message = parse_lines(&format!(
            "Subject: Survivor\nContent-Type: multipart/mixed; boundary=b\n\n\
             --b\nContent-Type: text/plain\n\nBody survives.\n\
             --b\n{broken}\
             --b\nContent-Type: application/pdf\n\
             Content-Disposition: attachment; filename=\"good.pdf\"\n\ngood\n--b--\n"
        ));
        assert_eq!(message.subject.as_deref(), Some("Survivor"), "{broken}");
        assert_eq!(text_of(&message), "Body survives.", "{broken}");
        assert!(
            filenames(&message).contains(&"good.pdf"),
            "{broken}: {:?}",
            filenames(&message)
        );
    }
}

// T10-AC3
#[test]
fn t10_ac3_broken_headers_keep_the_readable_ones() {
    let message = parse_lines(
        "From: mona@isupply.test\nSubject: =?utf-8?B?!!!?= =?no-such?Z?x?= tail\n\
         Content-Type: multipart/mixed\n\nbody\n",
    );
    assert_eq!(message.from, [address("", "mona@isupply.test")]);
    assert!(
        message
            .subject
            .as_deref()
            .is_some_and(|s| s.contains("tail")),
        "{:?}",
        message.subject
    );
}

// T10-AC3
#[test]
fn t10_ac3_very_deep_nesting_neither_crashes_nor_loses_the_headers() {
    let mut text = String::from("Subject: Deep\n");
    for level in 0..3000 {
        text.push_str(&format!(
            "Content-Type: multipart/mixed; boundary=\"n{level}\"\n\n--n{level}\n"
        ));
    }
    text.push_str("Content-Type: text/plain\n\nbottom\n");
    let message = parse_lines(&text);
    assert_eq!(message.subject.as_deref(), Some("Deep"));
}

// T10-AC3
#[test]
fn t10_ac3_truncated_fixtures_still_parse_and_keep_their_subject() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/email");
    let mut fixtures = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "eml") {
            continue;
        }
        fixtures += 1;
        let raw = std::fs::read(&path).unwrap();
        let header_end = raw
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .map(|at| at + 4)
            .or_else(|| raw.windows(2).position(|w| w == b"\n\n").map(|at| at + 2))
            .expect("a header block");
        let subject = parse(&raw).subject;
        for length in (0..raw.len()).step_by(7) {
            let message = parse(&raw[..length]);
            if length >= header_end {
                assert_eq!(message.subject, subject, "{path:?} cut at {length}");
            }
        }
    }
    assert!(fixtures >= 19, "only {fixtures} fixtures found");
}

// T10-AC3
#[test]
fn t10_ac3_bytes_that_are_not_mail_give_a_message_and_no_panic() {
    assert_eq!(parse(b"").subject, None);
    let noise: Vec<u8> = (0..4096u32).map(|i| (i * 7919 % 256) as u8).collect();
    assert!(parse(&noise).calendar.is_none());
}
