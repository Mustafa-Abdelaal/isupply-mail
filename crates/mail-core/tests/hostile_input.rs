//! Spoofed links, parts that must not vanish, raw legacy header bytes and the parser's limits
//! (docs/wayfinder/v1/tickets/10-mime-parsing.md, rules in docs/domain/mime.md).

use mail_core::html::risk_report;
use mail_core::mime::{Message, parse};

const MIB: usize = 1024 * 1024;
/// "مرحبا" in windows-1256.
const HELLO_1256: &[u8] = b"\xE3\xD1\xCD\xC8\xC7";
const HELLO: &str = "\u{645}\u{631}\u{62d}\u{628}\u{627}";

/// A message written with `\n` line ends, sent to the parser with CRLF.
fn parse_lines(text: &str) -> Message {
    parse(text.replace('\n', "\r\n").as_bytes())
}

/// The bytes of `template` with CRLF line ends and each `@` replaced by `bytes`.
fn with_raw(template: &str, bytes: &[u8]) -> Vec<u8> {
    let mut raw = Vec::new();
    for byte in template.replace('\n', "\r\n").bytes() {
        if byte == b'@' {
            raw.extend_from_slice(bytes);
        } else {
            raw.push(byte);
        }
    }
    raw
}

fn attachments(message: &Message) -> Vec<(Option<&str>, &str)> {
    message
        .attachments
        .iter()
        .map(|a| (a.filename.as_deref(), a.content_type.as_str()))
        .collect()
}

fn hit_a_limit(message: &Message) -> bool {
    message.defects.iter().any(|d| d == "LimitReachedDefect")
}

// T10-AC2: the HTML findings the fixtures check must not be fooled by a disguised host.
#[test]
fn t10_ac2_a_link_that_disguises_its_host_is_reported_as_mismatched() {
    for href in [
        "https://bank.com@evil.com/login",
        "https://bank.com @evil.com/login",
        r"https://evil.com\@bank.com",
        r"https:\\evil.com\bank.com",
    ] {
        let report = risk_report(&format!("<a href=\"{href}\">https://bank.com</a>"));
        let hosts: Vec<(&str, &str)> = report
            .mismatched_links
            .iter()
            .map(|l| (l.href_host.as_str(), l.text_host.as_str()))
            .collect();
        assert_eq!(hosts, [("evil.com", "bank.com")], "{href}");
    }
}

// T10-AC2
#[test]
fn t10_ac2_words_after_the_visible_url_are_not_part_of_its_host() {
    let report =
        risk_report("<a href=\"https://bank.com\">https://bank.com or write to help@other.com</a>");
    assert_eq!(report.mismatched_links, []);
}

// T10-AC1
#[test]
fn t10_ac1_a_named_inline_text_file_after_the_body_is_listed_as_an_attachment() {
    let message = parse_lines(
        "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/plain\n\nHello.\n\
         --b\nContent-Type: text/plain; name=\"notes.txt\"\n\
         Content-Disposition: inline; filename=\"notes.txt\"\n\nThe notes.\n--b--\n",
    );
    assert_eq!(message.body.text.as_deref(), Some("Hello."));
    assert_eq!(attachments(&message), [(Some("notes.txt"), "text/plain")]);
}

// T10-AC1
#[test]
fn t10_ac1_text_and_html_after_an_attachment_are_not_lost() {
    let message = parse_lines(
        "Content-Type: multipart/mixed; boundary=b\n\n--b\n\
         Content-Type: multipart/alternative; boundary=a\n\n\
         --a\nContent-Type: text/plain\n\nBefore.\n\
         --a\nContent-Type: text/html\n\n<p>Before</p>\n--a--\n\
         --b\nContent-Type: application/pdf\nContent-Disposition: attachment; filename=a.pdf\n\n\
         pdf\n--b\nContent-Type: text/plain\n\nAfter.\n\
         --b\nContent-Type: text/html\n\n<p>After</p>\n--b--\n",
    );
    assert_eq!(message.body.text.as_deref(), Some("Before."));
    assert_eq!(
        attachments(&message),
        [
            (Some("a.pdf"), "application/pdf"),
            (None, "text/plain"),
            (None, "text/html")
        ]
    );
}

// T10-AC3
#[test]
fn t10_ac3_an_unsplittable_multipart_after_the_body_is_listed_not_dropped() {
    let message = parse_lines(
        "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/plain\n\nBody.\n\
         --b\nContent-Type: multipart/mixed\n\nlost\n--b--\n",
    );
    assert_eq!(message.body.text.as_deref(), Some("Body."));
    assert_eq!(attachments(&message), [(None, "multipart/mixed")]);
    assert_eq!(message.attachments[0].size, 4);
}

// T10-AC3
#[test]
fn t10_ac3_raw_legacy_bytes_in_headers_are_read_in_the_body_charset() {
    let headers = "Subject: @\nFrom: \"@\" <mona@isupply.test>\n";
    let single = format!("{headers}Content-Type: text/plain; charset=CHARSET\n\nbody\n");
    let multipart = format!(
        "{headers}Content-Type: multipart/mixed; boundary=b\n\n--b\n\
         Content-Type: text/plain; charset=CHARSET\n\nbody\n--b--\n"
    );
    for template in [single, multipart] {
        // The same bytes are Arabic in one charset and Latin in the other.
        for (charset, want) in [
            ("windows-1256", HELLO),
            ("windows-1252", "\u{e3}\u{d1}\u{cd}\u{c8}\u{c7}"),
        ] {
            let template = template.replace("CHARSET", charset);
            let message = parse(&with_raw(&template, HELLO_1256));
            assert_eq!(message.subject.as_deref(), Some(want), "{template}");
            assert_eq!(message.from[0].name, want, "{template}");
        }
    }
}

// T10-AC3
#[test]
fn t10_ac3_raw_legacy_bytes_in_attachment_names_and_inner_subjects_survive() {
    let raw = with_raw(
        "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/plain\n\nHi.\n\
         --b\nContent-Type: application/pdf\nContent-Disposition: attachment; filename=\"@.pdf\"\n\n\
         pdf\n--b\nContent-Type: application/pdf; name=\"@.doc\"\n\ndoc\n\
         --b\nContent-Type: message/rfc822\n\nSubject: @\n\ninner\n--b--\n",
        HELLO_1256,
    );
    let message = parse(&raw);
    let names: Vec<Option<&str>> = attachments(&message).iter().map(|a| a.0).collect();
    let pdf = format!("{HELLO}.pdf");
    let doc = format!("{HELLO}.doc");
    assert_eq!(names, [Some(pdf.as_str()), Some(doc.as_str()), None]);
    assert_eq!(message.attached_messages[0].subject.as_deref(), Some(HELLO));
}

// T10-AC3
#[test]
fn t10_ac3_a_huge_body_is_cut_at_1_mib_on_a_character_boundary() {
    // One byte and then two-byte characters, so 1 MiB falls inside a character.
    let body = format!("a{}", "\u{645}".repeat(MIB));
    for kind in ["plain", "html"] {
        let message = parse_lines(&format!(
            "Content-Type: text/{kind}; charset=UTF-8\n\n{body}"
        ));
        let text = message.body.text.or(message.body.html.clone()).unwrap();
        assert_eq!(text.len(), MIB - 1, "{kind}");
        assert!(body.starts_with(&text), "{kind}");
        assert!(message.defects.iter().any(|d| d == "LimitReachedDefect"));
    }
    let small = parse_lines("Content-Type: text/plain\n\nshort\n");
    assert!(!hit_a_limit(&small));
}

// T10-AC3
#[test]
fn t10_ac3_nesting_past_the_depth_limit_is_recorded_and_not_opened() {
    let mut text = String::new();
    for level in 0..30 {
        text.push_str(&format!(
            "Content-Type: multipart/mixed; boundary=\"n{level}.\"\n\n--n{level}.\n"
        ));
    }
    text.push_str("Content-Type: application/pdf\nContent-Disposition: attachment\n\nbottom\n");
    let message = parse_lines(&text);
    assert!(hit_a_limit(&message), "{:?}", message.defects);
    assert!(
        message
            .attachments
            .iter()
            .all(|a| a.content_type != "application/pdf")
    );
}

// T10-AC3
#[test]
fn t10_ac3_parts_past_the_part_limit_are_recorded_and_not_opened() {
    let part = "--b\nContent-Type: application/pdf\n\npdf\n".repeat(600);
    let message = parse_lines(&format!(
        "Content-Type: multipart/mixed; boundary=b\n\n{part}--b--\n"
    ));
    assert!(hit_a_limit(&message), "{:?}", message.defects);
    assert!(
        message.attachments.len() <= 500,
        "{}",
        message.attachments.len()
    );
}

// T10-AC3
#[test]
fn t10_ac3_encoded_attached_messages_past_three_levels_are_recorded() {
    let nested = |levels: usize| {
        let mut inner = String::from("Subject: bottom\n\nbody\n");
        for _ in 0..levels {
            inner = format!(
                "Content-Type: message/rfc822\nContent-Transfer-Encoding: quoted-printable\n\n{}",
                inner.replace('=', "=3D")
            );
        }
        parse_lines(&inner)
    };
    assert!(!hit_a_limit(&nested(2)));
    let message = nested(6);
    assert!(hit_a_limit(&message), "{:?}", message.defects);
}
