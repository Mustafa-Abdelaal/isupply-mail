//! Message parsing: raw RFC 5322 bytes to the summary a client shows.
//!
//! `mail-parser` reads the MIME structure and undoes the encodings. What counts as a body, an
//! attachment or an inline part follows `scripts/email/emaillib.py` and `docs/domain/mime.md`.

use std::borrow::Cow;
use std::cell::OnceCell;

use mail_parser::{Charset, DateTime, HeaderForm, MessageParser, MessagePart, PartFlags};

use crate::filename;

/// Limits against hostile MIME (threat T11): what lies beyond them is not opened.
const MAX_DEPTH: usize = 20;
const MAX_PARTS: usize = 500;
/// The most decoded text kept of one part, in bytes of UTF-8 (threat T11).
const MAX_TEXT: usize = 1024 * 1024;

/// Reply and forward prefixes, including those of Arabic Outlook.
const REPLY_PREFIXES: [&str; 16] = [
    "re",
    "aw",
    "sv",
    "antw",
    "vs",
    "ref",
    "rif",
    "fw",
    "fwd",
    "tr",
    "wg",
    "enc",
    "rv",
    "رد",
    "إعادة توجيه",
    "توجيه",
];

/// One mailbox of an address header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    /// Decoded display name, empty when there is none.
    pub name: String,
    /// The address, lower-cased.
    pub address: String,
}

/// Which body the reader shows by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyKind {
    Text,
    Html,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {
    pub preferred: Option<BodyKind>,
    pub text: Option<String>,
    pub html: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    /// Decoded and neutralised: safe to show and to save under.
    pub filename: Option<String>,
    pub content_type: String,
    /// Size of the decoded content in bytes.
    pub size: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlinePart {
    /// Without angle brackets.
    pub content_id: String,
    pub content_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachedMessage {
    pub subject: Option<String>,
    /// Neutralised like [`Attachment::filename`].
    pub filename: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarInvite {
    pub method: Option<String>,
    pub summary: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub subject: Option<String>,
    pub normalized_subject: String,
    /// The Date header in UTC, as `2026-01-12T06:15:00+00:00`.
    pub date: Option<String>,
    /// Message ids keep their angle brackets.
    pub message_id: Option<String>,
    pub in_reply_to: Option<String>,
    pub references: Vec<String>,
    pub from: Vec<Address>,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub body: Body,
    pub attachments: Vec<Attachment>,
    pub inline_parts: Vec<InlinePart>,
    pub attached_messages: Vec<AttachedMessage>,
    pub calendar: Option<CalendarInvite>,
    /// Parser defects, named as in `fixtures/email/manifest.json`.
    pub defects: Vec<String>,
    /// Client warnings, for example about risky attachment names.
    pub warnings: Vec<String>,
}

/// Parses one message. It never fails: broken input is reported in [`Message::defects`].
pub fn parse(raw: &[u8]) -> Message {
    let mut message = Message {
        subject: None,
        normalized_subject: String::new(),
        date: None,
        message_id: None,
        in_reply_to: None,
        references: Vec::new(),
        from: Vec::new(),
        to: Vec::new(),
        cc: Vec::new(),
        body: Body {
            preferred: None,
            text: None,
            html: None,
        },
        attachments: Vec::new(),
        inline_parts: Vec::new(),
        attached_messages: Vec::new(),
        calendar: None,
        defects: Vec::new(),
        warnings: Vec::new(),
    };
    let parser = MessageParser::new()
        .max_depth(MAX_DEPTH)
        .max_parts(MAX_PARTS);
    let Some(parsed) = parser.parse(raw) else {
        return message;
    };
    let root = parsed.root_part();
    let charset = legacy_charset(root);
    read_headers(root, charset, &mut message);

    let mut candidates = Vec::new();
    read_part(root, charset, &mut message, &mut candidates);
    read_bodies(candidates, &mut message);
    message.body.preferred = preferred(&message.body);

    for part in parsed.parts() {
        read_defects(part, &mut message.defects);
    }
    message.defects.sort();
    message.defects.dedup();
    message
}

/// HTML when there is some, unless it is only white space and the text is not.
fn preferred(body: &Body) -> Option<BodyKind> {
    let blank = |s: &str| s.trim().is_empty();
    let text_has_content = body.text.as_deref().is_some_and(|text| !blank(text));
    match (&body.html, &body.text) {
        (Some(html), _) if !html.is_empty() && !(blank(html) && text_has_content) => {
            Some(BodyKind::Html)
        }
        (_, Some(_)) => Some(BodyKind::Text),
        _ => None,
    }
}

/// The charset for raw 8-bit header bytes that are not UTF-8: the one the message's first text part
/// declares, else Arabic.
fn legacy_charset(root: MessagePart<'_>) -> Charset {
    declared_charset(root).unwrap_or(Charset::Windows1256)
}

fn declared_charset(part: MessagePart<'_>) -> Option<Charset> {
    if part.is_multipart() {
        return part.children().find_map(declared_charset);
    }
    charset_label(part)
        .filter(|_| content_type(part).starts_with("text/"))
        .filter(|label| !label.eq_ignore_ascii_case("us-ascii"))
        .and_then(|label| Charset::from_label(label.as_bytes()))
        .filter(|charset| *charset != Charset::Utf8)
}

/// Raw header bytes as UTF-8: unchanged when they already are, else read in `charset`.
fn header_bytes(raw: &[u8], charset: Charset) -> Cow<'_, [u8]> {
    match std::str::from_utf8(raw) {
        Ok(_) => Cow::Borrowed(raw),
        Err(_) => Cow::Owned(charset.decode(raw).into_owned().into_bytes()),
    }
}

fn read_headers(root: MessagePart<'_>, charset: Charset, message: &mut Message) {
    // The first occurrence of a repeated header wins.
    let value = |name: &str| -> Option<Cow<'_, [u8]>> {
        let raw = root.headers().all(name).next()?.raw_value();
        Some(header_bytes(raw, charset))
    };
    let text = |name: &str| {
        value(name).map(|v| {
            let parsed = HeaderForm::Text.parse(&v);
            parsed.value().as_text().unwrap_or_default().trim().into()
        })
    };
    let ids = |name: &str| text(name).map_or_else(Vec::new, |t: String| message_ids(&t));
    let addresses = |name: &str| -> Vec<Address> {
        let Some(v) = value(name) else {
            return Vec::new();
        };
        let parsed = HeaderForm::Addresses.parse(&v);
        let Some(list) = parsed.value().as_address() else {
            return Vec::new();
        };
        list.mailboxes()
            .filter_map(|mailbox| {
                Some(Address {
                    name: mailbox.name().unwrap_or_default().to_string(),
                    address: mailbox.address()?.to_lowercase(),
                })
            })
            .collect()
    };

    message.subject = text("Subject");
    message.normalized_subject = normalize_subject(message.subject.as_deref().unwrap_or(""));
    message.date = value("Date")
        .and_then(|v| HeaderForm::Date.parse(&v).value().as_datetime())
        .filter(|date| date.is_valid())
        .map(utc);
    message.message_id = ids("Message-ID").into_iter().next();
    message.in_reply_to = ids("In-Reply-To").into_iter().next();
    message.references = ids("References");
    message.from = addresses("From");
    message.to = addresses("To");
    message.cc = addresses("Cc");
}

fn utc(date: DateTime) -> String {
    let d = DateTime::from_timestamp(date.to_timestamp());
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}+00:00",
        d.year, d.month, d.day, d.hour, d.minute, d.second
    )
}

/// Every `<...>` with no white space inside, brackets included.
fn message_ids(value: &str) -> Vec<String> {
    value
        .split('<')
        .skip(1)
        .filter_map(|rest| {
            let (id, _) = rest.split_once('>')?;
            (!id.is_empty() && !id.contains(char::is_whitespace)).then(|| format!("<{id}>"))
        })
        .collect()
}

/// The subject used to group threads: reply and forward prefixes and list tags removed.
fn normalize_subject(subject: &str) -> String {
    let mut rest = subject;
    while let Some(shorter) = strip_reply_prefix(rest).or_else(|| strip_list_tag(rest)) {
        rest = shorter;
    }
    rest.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `Re:`, `FW[2]:` and the like.
fn strip_reply_prefix(subject: &str) -> Option<&str> {
    let subject = subject.trim_start();
    REPLY_PREFIXES.iter().find_map(|prefix| {
        let head = subject.get(..prefix.len())?;
        if !head.eq_ignore_ascii_case(prefix) {
            return None;
        }
        let mut rest = subject.get(prefix.len()..)?.trim_start();
        if let Some(counter) = rest.strip_prefix('[') {
            let (number, after) = counter.split_once(']')?;
            if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            rest = after.trim_start();
        }
        rest.strip_prefix([':', '：'])
    })
}

fn strip_list_tag(subject: &str) -> Option<&str> {
    let (tag, rest) = subject.trim_start().strip_prefix('[')?.split_once(']')?;
    (1..=40).contains(&tag.chars().count()).then_some(rest)
}

/// A text or HTML part that may be a body.
struct Candidate<'m> {
    part: MessagePart<'m>,
    kind: BodyKind,
    name: Option<String>,
    /// Where it is listed if it is no body: how many attachments come before it.
    at: usize,
}

/// Whether two parts are versions of the same content: the nearest part that holds both is a
/// `multipart/alternative`.
fn are_alternatives(a: MessagePart<'_>, b: MessagePart<'_>) -> bool {
    let holders = |part| std::iter::successors(MessagePart::parent(&part), MessagePart::parent);
    holders(a)
        .find(|holder| holders(b).any(|other| other.id() == holder.id()))
        .is_some_and(|holder| content_type(holder) == "multipart/alternative")
}

/// The first body and its alternative of the other kind, if any, as indexes into `candidates`. Ones
/// with only white space are passed over for a later candidate with content; if all are blank, the
/// first stays.
///
/// `has_content` decodes a whole part and many candidates can share one alternative, so it is asked
/// at most once per candidate (threat T11).
fn choose_bodies(
    candidates: &[Candidate<'_>],
    has_content: impl Fn(usize) -> bool,
) -> (usize, Option<usize>) {
    let alternative_of = |i: usize| {
        let first = candidates.get(i)?;
        (i + 1..candidates.len()).find(|&j| {
            candidates[j].kind != first.kind && are_alternatives(first.part, candidates[j].part)
        })
    };
    let checked = vec![OnceCell::new(); candidates.len()];
    let content = |i: usize| *checked[i].get_or_init(|| has_content(i));
    let first = (0..candidates.len())
        .find(|&i| content(i) || alternative_of(i).is_some_and(content))
        .unwrap_or(0);
    (first, alternative_of(first))
}

/// Takes the bodies out of `candidates` and lists the others as attachments.
fn read_bodies(candidates: Vec<Candidate<'_>>, message: &mut Message) {
    let (first, second) = choose_bodies(&candidates, |i| {
        let text = decode_text(candidates[i].part, &mut Vec::new());
        !text.trim().is_empty()
    });

    let mut listed = 0;
    for (i, candidate) in candidates.into_iter().enumerate() {
        if i == first || Some(i) == second {
            let text = part_text(candidate.part, &mut message.warnings, &mut message.defects);
            match candidate.kind {
                BodyKind::Text => message.body.text = Some(text),
                BodyKind::Html => message.body.html = Some(text),
            }
        } else {
            let part = candidate.part;
            let name = candidate.name.as_deref();
            attach(part, &content_type(part), name, message);
            // Back to its place in the order of the parts.
            message.attachments[candidate.at + listed..].rotate_right(1);
            listed += 1;
        }
    }
}

/// Sorts a part and those below it into body candidates, attachments, inline parts and invites.
/// The parts of an attached message belong to that message and are not visited.
fn read_part<'m>(
    part: MessagePart<'m>,
    charset: Charset,
    message: &mut Message,
    candidates: &mut Vec<Candidate<'m>>,
) {
    if part.is_multipart() {
        for child in part.children() {
            read_part(child, charset, message, candidates);
        }
        return;
    }
    let content_type = content_type(part);
    // A multipart that could not be split is shown as text, so that nothing is lost.
    let shown_as = if content_type.starts_with("multipart/") {
        "text/plain"
    } else {
        content_type.as_str()
    };
    let disposition = part
        .content_disposition()
        .map(|d| d.ctype().to_ascii_lowercase());
    let disposition = disposition.as_deref();
    let name = attachment_name(part, charset);
    let name = name.as_deref();
    let content_id = part.content_id().filter(|id| !id.is_empty());
    let inline = |id: &str| InlinePart {
        content_id: id.to_string(),
        content_type: content_type.clone(),
    };

    if shown_as == "message/rfc822" || shown_as == "message/global" {
        let subject = part.nested().and_then(|nested| {
            let root = nested.root_part();
            let header = root.headers().all("Subject").next()?;
            let value = header_bytes(header.raw_value(), legacy_charset(root));
            let parsed = HeaderForm::Text.parse(&value);
            Some(parsed.value().as_text()?.trim().to_string())
        });
        let filename = attach(part, &content_type, name, message);
        message
            .attached_messages
            .push(AttachedMessage { subject, filename });
        return;
    }
    if shown_as == "text/calendar" {
        message.calendar = Some(calendar(part, &mut message.warnings, &mut message.defects));
        if disposition == Some("attachment") {
            attach(part, &content_type, name, message);
        }
        return;
    }

    let is_body_type = matches!(shown_as, "text/plain" | "text/html");
    if disposition == Some("attachment")
        || (name.is_some() && !(is_body_type && disposition == Some("inline")))
    {
        let related = part
            .parent()
            .is_some_and(|parent| self::content_type(parent) == "multipart/related");
        match content_id {
            Some(id) if related && disposition != Some("attachment") => {
                message.inline_parts.push(inline(id));
            }
            _ => {
                attach(part, &content_type, name, message);
            }
        }
        return;
    }
    let kind = match shown_as {
        "text/plain" => Some(BodyKind::Text),
        "text/html" => Some(BodyKind::Html),
        _ => None,
    };
    match (content_id, kind) {
        (Some(id), _) if shown_as.starts_with("image/") => message.inline_parts.push(inline(id)),
        (_, Some(kind)) => candidates.push(Candidate {
            part,
            kind,
            name: name.map(str::to_string),
            at: message.attachments.len(),
        }),
        // Everything else is listed so that it is not lost.
        _ => {
            attach(part, &content_type, name, message);
        }
    }
}

/// The `filename`, else the `name`, with raw 8-bit bytes read like those of other headers.
fn attachment_name(part: MessagePart<'_>, charset: Charset) -> Option<String> {
    let parameter = |header: &str, attribute: &str| {
        let field = part.headers().all(header).last()?;
        let value = header_bytes(field.raw_value(), charset);
        let parsed = HeaderForm::ContentType.parse(&value);
        let found = parsed.value().as_content_type()?.attribute(attribute)?;
        Some(found.to_string())
    };
    parameter("Content-Disposition", "filename")
        .or_else(|| parameter("Content-Type", "name"))
        .filter(|name| !name.is_empty())
}

/// Lists `part` as an attachment and returns the safe form of its name.
fn attach(
    part: MessagePart<'_>,
    content_type: &str,
    name: Option<&str>,
    message: &mut Message,
) -> Option<String> {
    let filename = name.and_then(|name| {
        let (safe, risks) = filename::neutralise(name);
        let warnings = risks.iter().map(|r| format!("attachment filename: {r}"));
        message.warnings.extend(warnings);
        safe
    });
    message.attachments.push(Attachment {
        filename: filename.clone(),
        content_type: content_type.to_string(),
        // Measured without decoding, so a large attachment is not copied.
        size: part.decoded_len(),
    });
    filename
}

/// The declared `type/subtype`, or the default for a part without a readable one.
fn content_type(part: MessagePart<'_>) -> String {
    let declared = part
        .content_type()
        .and_then(|t| Some(format!("{}/{}", t.ctype(), t.subtype()?)));
    match declared {
        Some(declared) => declared.to_ascii_lowercase(),
        None if part.is_message() => "message/rfc822".to_string(),
        None => "text/plain".to_string(),
    }
}

fn charset_label(part: MessagePart<'_>) -> Option<&str> {
    part.content_type()?.attribute("charset")
}

/// The text of a part, cut at [`MAX_TEXT`].
fn part_text(
    part: MessagePart<'_>,
    warnings: &mut Vec<String>,
    defects: &mut Vec<String>,
) -> String {
    let mut text = decode_text(part, warnings);
    if text.len() > MAX_TEXT {
        let mut end = MAX_TEXT;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
        text.shrink_to_fit();
        defects.push("LimitReachedDefect".to_string());
    }
    text
}

/// Its declared charset, else UTF-8, else windows-1256 (which reads any byte).
fn decode_text(part: MessagePart<'_>, warnings: &mut Vec<String>) -> String {
    let bytes = part.decoded();
    if let Some(label) = charset_label(part).filter(|l| !l.eq_ignore_ascii_case("us-ascii")) {
        if let Some(charset) = Charset::from_label(label.as_bytes()) {
            let (text, malformed) = charset.decode_checked(&bytes);
            if !malformed {
                return text.into_owned();
            }
        }
        warnings.push(format!(
            "charset {label:?} failed to decode part; used fallback"
        ));
    }
    match std::str::from_utf8(&bytes) {
        Ok(text) => text.to_string(),
        Err(_) => Charset::Windows1256.decode(&bytes).into_owned(),
    }
}

/// The method and title of an iCalendar part.
fn calendar(
    part: MessagePart<'_>,
    warnings: &mut Vec<String>,
    defects: &mut Vec<String>,
) -> CalendarInvite {
    let ics = part_text(part, warnings, defects)
        .replace("\r\n", "\n")
        .replace("\n ", "")
        .replace("\n\t", "");
    let method = part
        .content_type()
        .and_then(|t| t.attribute("method"))
        .or_else(|| ics.lines().find_map(|line| line.strip_prefix("METHOD:")))
        .map(|method| method.trim().to_uppercase())
        .filter(|method| !method.is_empty());
    let summary = ics.lines().find_map(|line| {
        let rest = line.strip_prefix("SUMMARY")?;
        if !rest.starts_with([':', ';']) {
            return None;
        }
        Some(rest.split_once(':')?.1.trim().to_string())
    });
    CalendarInvite { method, summary }
}

fn read_defects(part: MessagePart<'_>, defects: &mut Vec<String>) {
    let flags = part.flags();
    let mut defect = |name: &str| defects.push(name.to_string());
    if flags.contains(PartFlags::UNTERMINATED) {
        defect("CloseBoundaryNotFoundDefect");
    }
    let limits = PartFlags::LIMIT_REACHED | PartFlags::HEADER_LIMIT | PartFlags::NESTING_LIMIT;
    if flags.intersects(limits) {
        defect("LimitReachedDefect");
    } else if !part.is_multipart() && content_type(part).starts_with("multipart/") {
        let boundary = part.content_type().and_then(|t| t.attribute("boundary"));
        if boundary.is_none_or(str::is_empty) {
            defect("NoBoundaryInMultipartDefect");
        } else {
            defect("StartBoundaryNotFoundDefect");
        }
    }
}

#[cfg(test)]
mod tests;
