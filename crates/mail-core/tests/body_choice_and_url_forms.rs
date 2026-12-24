//! Which parts are bodies, and the URL forms browsers accept
//! (docs/wayfinder/v1/tickets/10-mime-parsing.md, rules in docs/domain/mime.md).

use mail_core::html::risk_report;
use mail_core::mime::{BodyKind, Message, parse};

/// A message written with `\n` line ends, sent to the parser with CRLF.
fn parse_lines(text: &str) -> Message {
    parse(text.replace('\n', "\r\n").as_bytes())
}

fn attachments(message: &Message) -> Vec<(Option<&str>, &str)> {
    message
        .attachments
        .iter()
        .map(|a| (a.filename.as_deref(), a.content_type.as_str()))
        .collect()
}

/// A `multipart/mixed` message of `parts`, each written with its headers.
fn mixed(parts: &[&str]) -> Message {
    let parts: String = parts.iter().map(|p| format!("--b\n{p}\n")).collect();
    parse_lines(&format!(
        "Content-Type: multipart/mixed; boundary=b\n\n{parts}--b--\n"
    ))
}

// T10-AC1
#[test]
fn t10_ac1_a_named_inline_text_file_after_an_html_body_is_listed_as_an_attachment() {
    let message = mixed(&[
        "Content-Type: text/html\n\n<p>Hello.</p>",
        "Content-Type: text/plain; name=\"notes.txt\"\n\
         Content-Disposition: inline; filename=\"notes.txt\"\n\nThe notes.",
    ]);
    assert_eq!(message.body.text, None);
    assert_eq!(message.body.html.as_deref(), Some("<p>Hello.</p>"));
    assert_eq!(attachments(&message), [(Some("notes.txt"), "text/plain")]);
}

// T10-AC1
#[test]
fn t10_ac1_text_after_an_html_body_and_a_file_is_listed_not_hidden() {
    let message = mixed(&[
        "Content-Type: text/html\n\n<p>Before</p>",
        "Content-Type: application/pdf\nContent-Disposition: attachment; filename=a.pdf\n\npdf",
        "Content-Type: text/plain\n\nAfter.",
    ]);
    assert_eq!(message.body.text, None);
    assert_eq!(
        attachments(&message),
        [(Some("a.pdf"), "application/pdf"), (None, "text/plain")]
    );
}

// T10-AC1
#[test]
fn t10_ac1_an_html_footer_does_not_replace_a_text_body() {
    let message = mixed(&[
        "Content-Type: text/plain\n\nThe message.",
        "Content-Type: text/html\n\n<p>Footer</p>",
    ]);
    assert_eq!(message.body.preferred, Some(BodyKind::Text));
    assert_eq!(message.body.text.as_deref(), Some("The message."));
    assert_eq!(message.body.html, None);
    assert_eq!(attachments(&message), [(None, "text/html")]);
}

// T10-AC1
#[test]
fn t10_ac1_versions_of_one_alternative_are_both_bodies_however_deeply_wrapped() {
    let message = parse_lines(
        "Content-Type: multipart/alternative; boundary=a\n\n\
         --a\nContent-Type: text/plain\n\nHello.\n\
         --a\nContent-Type: multipart/related; boundary=r\n\n\
         --r\nContent-Type: text/html\n\n<p>Hello.</p>\n--r--\n--a--\n",
    );
    assert_eq!(message.body.preferred, Some(BodyKind::Html));
    assert_eq!(message.body.text.as_deref(), Some("Hello."));
    assert_eq!(message.body.html.as_deref(), Some("<p>Hello.</p>"));
    assert_eq!(attachments(&message), []);
}

// T10-AC1
#[test]
fn t10_ac1_a_blank_text_part_does_not_hide_the_html_message_after_it() {
    let message = mixed(&[
        "Content-Type: text/plain\n\n  \n",
        "Content-Type: text/html\n\n<p>The message.</p>",
    ]);
    assert_eq!(message.body.preferred, Some(BodyKind::Html));
    assert_eq!(message.body.html.as_deref(), Some("<p>The message.</p>"));
    assert_eq!(message.body.text, None);
    assert_eq!(attachments(&message), [(None, "text/plain")]);
}

// T10-AC1
#[test]
fn t10_ac1_a_blank_text_part_does_not_hide_the_text_after_a_file() {
    let message = mixed(&[
        "Content-Type: text/plain\n\n",
        "Content-Type: application/pdf\nContent-Disposition: attachment; filename=a.pdf\n\npdf",
        "Content-Type: text/plain\n\nThe message.",
    ]);
    assert_eq!(message.body.text.as_deref(), Some("The message."));
    assert_eq!(
        attachments(&message),
        [(None, "text/plain"), (Some("a.pdf"), "application/pdf")]
    );
}

// T10-AC1
#[test]
fn t10_ac1_an_alternative_after_a_blank_part_keeps_both_its_versions() {
    let message = mixed(&[
        "Content-Type: text/plain\n\n",
        "Content-Type: multipart/alternative; boundary=a\n\n\
         --a\nContent-Type: text/plain\n\n\n\
         --a\nContent-Type: text/html\n\n<p>The message.</p>\n--a--",
    ]);
    assert_eq!(message.body.preferred, Some(BodyKind::Html));
    assert_eq!(message.body.text.as_deref(), Some(""));
    assert_eq!(message.body.html.as_deref(), Some("<p>The message.</p>"));
    assert_eq!(attachments(&message), [(None, "text/plain")]);
}

// T10-AC1
#[test]
fn t10_ac1_the_first_part_stays_the_body_when_every_part_is_blank() {
    let message = mixed(&[
        "Content-Type: text/plain\n\n",
        "Content-Type: text/html\n\n \n",
    ]);
    assert_eq!(message.body.preferred, Some(BodyKind::Text));
    assert_eq!(message.body.text.as_deref(), Some(""));
    assert_eq!(attachments(&message), [(None, "text/html")]);
}

/// Forms a browser reads as `https://evil.com/...`, as written in an HTML attribute.
const DISGUISED: [&str; 8] = [
    "///evil.com/p.gif",
    "https:/evil.com/p.gif",
    r"https:\evil.com\p.gif",
    r"https:\\evil.com\p.gif",
    "https:///evil.com/p.gif",
    "ht&#9;tps://evil.com/p.gif",
    "https:&#13;&#10;//evil.com/p.gif",
    "&#1; https://evil.com/p.gif",
];

// T10-AC2: the HTML findings the fixtures check must not be fooled by a disguised URL.
#[test]
fn t10_ac2_a_link_in_any_form_browsers_accept_is_checked_for_a_mismatch() {
    for href in DISGUISED {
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
fn t10_ac2_remote_images_and_tracking_pixels_are_found_in_any_form_browsers_accept() {
    let protocol_relative = [r"\\evil.com\p.gif", r"/\evil.com/p.gif"];
    for src in DISGUISED.into_iter().chain(protocol_relative) {
        let report = risk_report(&format!("<img src=\"{src}\" width=\"1\" height=\"1\">"));
        assert_eq!(report.remote_resources, 1, "{src}");
        assert_eq!(report.tracking_pixels, 1, "{src}");
    }
    for src in ["cid:logo", "images/p.gif", "/p.gif"] {
        let report = risk_report(&format!("<img src=\"{src}\">"));
        assert_eq!(report.remote_resources, 0, "{src}");
    }
}
