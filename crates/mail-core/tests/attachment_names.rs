//! Hostile attachment names are made safe before anyone sees or saves them
//! (docs/wayfinder/v1/tickets/10-mime-parsing.md, rules in docs/domain/mime.md).

use std::path::PathBuf;

use mail_core::mime::{Message, parse};

const BIDI: [char; 11] = [
    '\u{200e}', '\u{200f}', '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}',
    '\u{2067}', '\u{2068}', '\u{2069}',
];

/// Why `name` is not safe to show or to save under, if it is not.
fn danger(name: &str) -> Option<&'static str> {
    let stem = name.split('.').next().unwrap_or("").trim().to_lowercase();
    let numbered = |prefix: &str| {
        stem.strip_prefix(prefix)
            .is_some_and(|n| n.len() == 1 && "123456789".contains(n))
    };
    if name.trim().is_empty() {
        Some("empty")
    } else if name.contains(['/', '\\']) {
        Some("path separator")
    } else if name.contains("..") || name.trim() == "." {
        Some("dot-dot")
    } else if name.chars().any(char::is_control) {
        Some("control character")
    } else if name.contains(BIDI) {
        Some("bidi control")
    } else if ["con", "prn", "aux", "nul"].contains(&stem.as_str())
        || numbered("com")
        || numbered("lpt")
    {
        Some("reserved Windows name")
    } else {
        None
    }
}

fn percent(name: &str) -> String {
    name.bytes().map(|b| format!("%{b:02X}")).collect()
}

/// A message with one attachment whose headers are `headers`.
fn with_attachment(content_type: &str, headers: &str, content: &str) -> Message {
    let text = format!(
        "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: text/plain\n\nHi.\n\
         --b\nContent-Type: {content_type}\n{headers}\n{content}\n--b--\n"
    );
    parse(text.replace('\n', "\r\n").as_bytes())
}

/// The attachment named `name`, spelled with RFC 2231 so any character can be sent.
fn named(name: &str) -> Message {
    let header = format!(
        "Content-Disposition: attachment; filename*=UTF-8''{}\n",
        percent(name)
    );
    with_attachment("application/octet-stream", &header, "data")
}

fn only_filename(message: &Message) -> Option<&str> {
    assert_eq!(message.attachments.len(), 1, "{:?}", message.attachments);
    message.attachments[0].filename.as_deref()
}

/// The neutralised name of `raw`, which must exist, be safe and end with `ending`.
fn assert_neutralised(message: &Message, raw: &str, ending: &str) {
    let name = only_filename(message).unwrap_or_else(|| panic!("{raw:?} lost its name"));
    assert_eq!(danger(name), None, "{raw:?} became {name:?}");
    assert!(name.ends_with(ending), "{raw:?} became {name:?}");
}

fn warned(message: &Message, warning: &str) -> bool {
    message.warnings.iter().any(|w| w.contains(warning))
}

// T10-AC4
#[test]
fn t10_ac4_the_spoofing_fixture_gets_safe_names_and_every_warning() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/email/019-attachment-filename-spoofing.eml");
    let message = parse(&std::fs::read(path).unwrap());
    let names: Vec<&str> = message
        .attachments
        .iter()
        .map(|a| a.filename.as_deref().expect("a name"))
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
    for name in &names {
        assert_eq!(danger(name), None, "{name:?}");
    }
    // The real extension stays visible, and the reserved name keeps its own.
    assert!(names[0].starts_with("invoice-2026"), "{names:?}");
    assert!(names[0].ends_with(".exe"), "{names:?}");
    assert!(names[1].ends_with("evil.bat"), "{names:?}");
    assert!(names[2].ends_with(".txt"), "{names:?}");
    for warning in [
        "bidi_control_chars",
        "executable_extension",
        "path_traversal",
        "windows_reserved_name",
    ] {
        assert!(
            warned(&message, warning),
            "{warning}: {:?}",
            message.warnings
        );
    }
}

// T10-AC4
#[test]
fn t10_ac4_path_separators_are_removed() {
    for (raw, ending) in [
        ("../../etc/passwd", "passwd"),
        ("..\\..\\Windows\\System32\\evil.dll", "evil.dll"),
        ("/etc/cron.d/job", "job"),
        ("C:\\Users\\Public\\run.bat", "run.bat"),
        ("reports/march.pdf", "march.pdf"),
    ] {
        let message = named(raw);
        assert_neutralised(&message, raw, ending);
        assert!(
            warned(&message, "path_traversal"),
            "{raw:?}: {:?}",
            message.warnings
        );
    }
}

// T10-AC4
#[test]
fn t10_ac4_control_characters_are_removed() {
    let raw = "a\r\nb\0c\td\u{1b}e\u{7f}f\u{85}.txt";
    assert_neutralised(&named(raw), raw, ".txt");
    assert!(warned(&named(raw), "control_chars"));
}

// T10-AC4
#[test]
fn t10_ac4_every_bidi_control_is_removed() {
    for control in BIDI {
        let raw = format!("in{control}voice.pdf");
        let message = named(&raw);
        assert_neutralised(&message, &raw, "voice.pdf");
        assert!(warned(&message, "bidi_control_chars"), "{raw:?}");
    }
}

// T10-AC4
#[test]
fn t10_ac4_reserved_windows_names_are_changed() {
    for (raw, ending) in [
        ("CON", ""),
        ("con.txt", ".txt"),
        ("PRN.pdf", ".pdf"),
        ("Aux", ""),
        ("nul.tar.gz", ".tar.gz"),
        ("COM1.log", ".log"),
        ("lpt9", ""),
        ("CON .txt", ".txt"),
        // Hidden behind a bidi control.
        ("C\u{202e}ON.txt", ".txt"),
    ] {
        let message = named(raw);
        assert_neutralised(&message, raw, ending);
        assert!(warned(&message, "windows_reserved_name"), "{raw:?}");
    }
}

// T10-AC4
#[test]
fn t10_ac4_names_made_only_of_dangerous_characters_never_come_through() {
    for raw in ["..", ".", "../..", "\u{202e}", "/", "\\", "\r\n"] {
        let message = named(raw);
        // Either no name at all or a safe stand-in.
        if let Some(name) = only_filename(&message) {
            assert_eq!(danger(name), None, "{raw:?} became {name:?}");
        }
    }
}

// T10-AC4
#[test]
fn t10_ac4_names_from_the_content_type_are_neutralised_too() {
    let message = with_attachment(
        "application/octet-stream; name=\"../../evil.exe\"",
        "",
        "data",
    );
    assert_neutralised(&message, "../../evil.exe", "evil.exe");
}

// T10-AC4
#[test]
fn t10_ac4_the_name_of_an_attached_message_is_neutralised_everywhere() {
    let message = with_attachment(
        "message/rfc822",
        "Content-Disposition: attachment; filename=\"../../CON.eml\"\n",
        "Subject: Inner\n\nInner body.",
    );
    assert_neutralised(&message, "../../CON.eml", ".eml");
    assert_eq!(message.attached_messages.len(), 1);
    let name = message.attached_messages[0]
        .filename
        .as_deref()
        .expect("a name");
    assert_eq!(danger(name), None, "{name:?}");
}

// T10-AC4
#[test]
fn t10_ac4_ordinary_names_are_left_alone() {
    for raw in [
        "report (final) v2.pdf",
        "console.log",
        "compass.txt",
        "com10.txt",
        "my.con.pdf",
        "Q1.budget.2026.xlsx",
        "\u{641}\u{627}\u{62a}\u{648}\u{631}\u{629} \u{631}\u{642}\u{645} 117.pdf",
    ] {
        let message = named(raw);
        assert_eq!(only_filename(&message), Some(raw));
        assert!(
            message.warnings.is_empty(),
            "{raw:?}: {:?}",
            message.warnings
        );
    }
}
