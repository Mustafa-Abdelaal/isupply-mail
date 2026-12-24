//! What can only be seen from inside the parser.

use std::cell::RefCell;

use super::*;

// T10-AC3: checking a part decodes all of it, so hostile mail must not make that repeat (T11).
#[test]
fn t10_ac3_each_part_is_checked_for_content_once_however_many_share_an_alternative() {
    const TEXTS: usize = 490;
    let texts = "--a\r\nContent-Type: text/plain\r\n\r\n \r\n".repeat(TEXTS);
    let html = " ".repeat(64 * 1024);
    let raw = format!(
        "Content-Type: multipart/alternative; boundary=a\r\n\r\n{texts}\
         --a\r\nContent-Type: text/html\r\n\r\n{html}\r\n--a--\r\n"
    );
    let parsed = MessageParser::new().parse(raw.as_bytes()).unwrap();
    let mut message = parse(b"");
    let mut candidates = Vec::new();
    read_part(
        parsed.root_part(),
        Charset::Utf8,
        &mut message,
        &mut candidates,
    );

    let checks = RefCell::new(vec![0; candidates.len()]);
    let chosen = choose_bodies(&candidates, |i| {
        checks.borrow_mut()[i] += 1;
        false
    });

    assert_eq!(chosen, (0, Some(TEXTS)));
    assert_eq!(checks.into_inner(), vec![1; TEXTS + 1]);

    let message = parse(raw.as_bytes());
    assert_eq!(message.body.text.as_deref(), Some(" "));
    assert_eq!(message.body.html, Some(html));
    assert_eq!(message.attachments.len(), TEXTS - 1);
}
