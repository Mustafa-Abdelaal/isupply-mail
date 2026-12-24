//! A blank HTML version of a message does not hide the text version
//! (docs/wayfinder/v1/tickets/10-mime-parsing.md, rules in docs/domain/mime.md).

use mail_core::mime::{BodyKind, parse};

// T10-AC1
#[test]
fn t10_ac1_text_is_preferred_over_a_blank_html_version_of_it() {
    for html in ["", "   ", "\r\n\r\n", " \t\r\n "] {
        let message = parse(
            format!(
                "Content-Type: multipart/alternative; boundary=a\r\n\r\n\
                 --a\r\nContent-Type: text/plain\r\n\r\nThe message.\r\n\
                 --a\r\nContent-Type: text/html\r\n\r\n{html}\r\n--a--\r\n"
            )
            .as_bytes(),
        );
        assert_eq!(message.body.preferred, Some(BodyKind::Text), "{html:?}");
        assert_eq!(message.body.text.as_deref(), Some("The message."));
        assert_eq!(message.body.html.as_deref(), Some(html));
        assert_eq!(message.attachments, [], "{html:?}");
    }
}
