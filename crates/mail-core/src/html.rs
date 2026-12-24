//! What is risky in an HTML body. This reports; it does not sanitise.
//!
//! The rules mirror `scripts/email/emaillib.py::html_findings`.

use std::cell::RefCell;
use std::collections::BTreeMap;

use html5ever::tendril::StrTendril;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{
    BufferQueue, Tag, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer, TokenizerOpts,
};

/// A link whose visible URL names another host than its target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MismatchedLink {
    pub href_host: String,
    pub text_host: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RiskReport {
    /// Dangerous constructs by name (`script`, `iframe`, ...) with how often each occurs.
    pub dangerous: BTreeMap<String, usize>,
    pub remote_resources: usize,
    pub tracking_pixels: usize,
    pub mismatched_links: Vec<MismatchedLink>,
}

pub fn risk_report(html: &str) -> RiskReport {
    let tokenizer = Tokenizer::new(Sink::default(), TokenizerOpts::default());
    let input = BufferQueue::default();
    input.push_back(StrTendril::from_slice(html));
    // The sink never pauses the tokenizer, so one call reads everything.
    let _ = tokenizer.feed(&input);
    tokenizer.end();
    let mut scan = tokenizer.sink.0.take();
    scan.end_style();
    scan.end_link();
    scan.report
}

#[derive(Default)]
struct Sink(RefCell<Scan>);

impl TokenSink for Sink {
    type Handle = ();

    fn process_token(&self, token: Token, _line: u64) -> TokenSinkResult<()> {
        let mut scan = self.0.borrow_mut();
        match token {
            Token::TagToken(tag) if tag.kind == TagKind::StartTag => return scan.start_tag(&tag),
            Token::TagToken(tag) => match &*tag.name {
                "style" => scan.end_style(),
                "a" => scan.end_link(),
                _ => {}
            },
            Token::CharacterTokens(text) => {
                if let Some(style) = &mut scan.style {
                    style.push_str(&text);
                }
                if let Some((_, shown)) = &mut scan.link {
                    shown.push_str(&text);
                }
            }
            _ => {}
        }
        TokenSinkResult::Continue
    }
}

#[derive(Default)]
struct Scan {
    report: RiskReport,
    /// The content of the open `<style>` element.
    style: Option<String>,
    /// Target and visible text of the open link.
    link: Option<(String, String)>,
}

impl Scan {
    fn flag(&mut self, kind: &str) {
        *self.report.dangerous.entry(kind.to_string()).or_insert(0) += 1;
    }

    fn start_tag(&mut self, tag: &Tag) -> TokenSinkResult<()> {
        let name: &str = &tag.name;
        let attr = |wanted: &str| -> &str {
            tag.attrs
                .iter()
                .find(|a| &*a.name.local == wanted)
                .map_or("", |a| &a.value)
        };
        match name {
            "script" => self.flag("script"),
            "iframe" | "frame" | "frameset" => self.flag("iframe"),
            "object" | "embed" | "applet" => self.flag("object_embed"),
            "form" | "input" | "button" | "textarea" | "select" => self.flag("form"),
            "meta" if attr("http-equiv").eq_ignore_ascii_case("refresh") => {
                self.flag("meta_refresh");
            }
            "base" => self.flag("base_tag"),
            "link"
                if attr("rel").to_lowercase().contains("stylesheet") && is_remote(attr("href")) =>
            {
                self.report.remote_resources += 1;
            }
            "svg" => self.flag("svg"),
            _ => {}
        }
        for a in &tag.attrs {
            self.attribute(&a.name.local, &a.value);
        }
        if name == "img" && is_remote(attr("src")) {
            let tiny = |size: &str| matches!(size.trim(), "0" | "1");
            let style = attr("style").replace(' ', "").to_lowercase();
            if (tiny(attr("width")) && tiny(attr("height")))
                || (style.contains("width:1px") && style.contains("height:1px"))
            {
                self.report.tracking_pixels += 1;
            }
        }
        match name {
            "a" => {
                self.end_link();
                self.link = Some((attr("href").to_string(), String::new()));
                TokenSinkResult::Continue
            }
            // Their content is text, not markup.
            "style" => {
                self.style = Some(String::new());
                TokenSinkResult::RawData(RawKind::Rawtext)
            }
            "script" => TokenSinkResult::RawData(RawKind::ScriptData),
            _ => TokenSinkResult::Continue,
        }
    }

    fn attribute(&mut self, name: &str, value: &str) {
        if name.starts_with("on") {
            self.flag("event_handler");
        }
        if name == "srcdoc" {
            self.flag("srcdoc");
        }
        let loads = matches!(
            name,
            "src" | "background" | "poster" | "srcset" | "lowsrc" | "dynsrc"
        );
        let links = matches!(name, "href" | "action" | "formaction" | "data");
        if loads || links || name.ends_with(":href") {
            let url: String = value
                .chars()
                .filter(|c| *c > ' ')
                .collect::<String>()
                .to_lowercase();
            if url.starts_with("javascript:") || url.starts_with("vbscript:") {
                self.flag("javascript_url");
            } else if url.starts_with("data:text/html") {
                self.flag("data_html_url");
            }
            if loads && is_remote(value) {
                self.report.remote_resources += 1;
            }
        }
        if name == "style" {
            self.css(value);
        }
    }

    fn css(&mut self, css: &str) {
        let css = css.to_ascii_lowercase();
        let followed = |word: &str, next: char| {
            css.match_indices(word)
                .any(|(at, _)| css[at + word.len()..].trim_start().starts_with(next))
        };
        if followed("expression", '(')
            || followed("javascript", ':')
            || followed("behavior", ':')
            || css.contains("-moz-binding")
        {
            self.flag("css_expression");
        }
        self.report.remote_resources += css
            .split("url(")
            .skip(1)
            .filter(|rest| {
                let rest = rest.trim_start();
                let rest = rest.strip_prefix(['\'', '"']).unwrap_or(rest);
                is_remote(rest)
            })
            .count();
        if css.contains("@import") {
            self.flag("css_import");
        }
    }

    fn end_style(&mut self) {
        if let Some(css) = self.style.take() {
            self.css(&css);
        }
    }

    fn end_link(&mut self) {
        let Some((href, text)) = self.link.take() else {
            return;
        };
        let text = text.trim().to_lowercase();
        let shows_url = ["http://", "https://", "www."]
            .iter()
            .any(|start| text.starts_with(start));
        // In visible text the words after the URL are not part of it.
        let shown = text.split_whitespace().next().unwrap_or_default();
        let hosts = (
            host(&as_browsers_read(&href)),
            host(&shown.replace('\\', "/")),
        );
        if let (true, (Some(href_host), Some(text_host))) = (shows_url, hosts)
            && href_host != text_host
        {
            self.report.mismatched_links.push(MismatchedLink {
                href_host,
                text_host,
            });
        }
    }
}

/// A URL from the markup as a browser reads it: lower-cased, without tabs, line breaks and leading
/// spaces or control characters, with `\` as `/`, and with `//` after `http:` or `https:` however
/// many slashes were written. More than two slashes at the start count as two.
fn as_browsers_read(url: &str) -> String {
    let url: String = url
        .chars()
        .filter(|c| !matches!(c, '\t' | '\r' | '\n'))
        .collect();
    let url = url
        .trim_start_matches(|c| c <= ' ')
        .to_lowercase()
        .replace('\\', "/");
    for scheme in ["http:", "https:"] {
        if let Some(rest) = url.strip_prefix(scheme) {
            return format!("{scheme}//{}", rest.trim_start_matches('/'));
        }
    }
    if url.starts_with("//") {
        return format!("//{}", url.trim_start_matches('/'));
    }
    url
}

/// Whether loading `url` would reach the network: `http:`, `https:` or protocol-relative.
fn is_remote(url: &str) -> bool {
    let url = as_browsers_read(url);
    ["http://", "https://", "//"]
        .iter()
        .any(|start| url.starts_with(start))
}

/// The host a URL, or a bare `www.` address, points to. It takes a lower-cased URL with `/` only.
fn host(url: &str) -> Option<String> {
    let after_scheme = url.split_once("//").filter(|(scheme, _)| {
        scheme.is_empty()
            || scheme.strip_suffix(':').is_some_and(|s| {
                s.starts_with(|c: char| c.is_ascii_alphabetic())
                    && s.chars()
                        .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
            })
    });
    let rest = match after_scheme {
        Some((_, rest)) => rest,
        None if url.starts_with("www.") => url,
        None => return None,
    };
    let authority = rest.split(['/', '?', '#']).next()?;
    // What stands before `@` is a user name, spaces and all: a common way to disguise the real host.
    let host = authority.rsplit('@').next()?.split(':').next()?.trim();
    (!host.is_empty()).then(|| host.to_string())
}
