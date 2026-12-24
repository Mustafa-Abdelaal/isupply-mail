//! Fixture conformance runner: every message in `fixtures/email/manifest.json` against its `expect` block.
//! The rules mirror `scripts/tests/_support.py::conformance_errors`.

use std::path::PathBuf;

use mail_core::mime::{Address, BodyKind};
use serde_json::{Value, json};

/// Fixtures that may fail without failing the suite (they are reported instead).
pub const PENDING: &[&str] = &[];

/// The answer of a parser that does not exist, used to prove the runner reports one.
#[derive(Debug)]
pub struct NotImplemented;

#[derive(Debug, Default)]
pub struct Report {
    pub passed: Vec<String>,
    pub pending: Vec<String>,
    pub failed: Vec<(String, Vec<String>)>,
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "conformance: {} passed, {} pending, {} failed",
            self.passed.len(),
            self.pending.len(),
            self.failed.len()
        )?;
        for file in &self.pending {
            writeln!(f, "  pending: {file}")?;
        }
        for (file, errors) in &self.failed {
            writeln!(f, "  failed: {file}: {}", errors.join("; "))?;
        }
        Ok(())
    }
}

fn addresses(list: &[Address]) -> Value {
    list.iter()
        .map(|a| json!({"name": a.name, "address": a.address}))
        .collect()
}

/// The parser's answer in the shape of `scripts/email/emaillib.py::summarize`.
pub fn summarize(raw: &[u8]) -> Result<Value, NotImplemented> {
    let message = mail_core::mime::parse(raw);
    let preferred = message.body.preferred.map(|kind| match kind {
        BodyKind::Text => "text/plain",
        BodyKind::Html => "text/html",
    });
    let findings = message.body.html.as_deref().map(|html| {
        let report = mail_core::html::risk_report(html);
        let links: Vec<Value> = report
            .mismatched_links
            .iter()
            .map(|l| json!({"href_host": l.href_host, "text_host": l.text_host}))
            .collect();
        json!({
            "dangerous": report.dangerous,
            "remote_resources": report.remote_resources,
            "tracking_pixels": report.tracking_pixels,
            "mismatched_links": links,
        })
    });
    let attachments: Vec<Value> = message
        .attachments
        .iter()
        .map(|a| json!({"filename": a.filename, "content_type": a.content_type, "size": a.size}))
        .collect();
    let inline_parts: Vec<Value> = message
        .inline_parts
        .iter()
        .map(|p| json!({"content_id": p.content_id, "content_type": p.content_type}))
        .collect();
    let attached_messages: Vec<Value> = message
        .attached_messages
        .iter()
        .map(|m| json!({"subject": m.subject, "filename": m.filename}))
        .collect();
    let calendar = message
        .calendar
        .as_ref()
        .map(|c| json!({"method": c.method, "summary": c.summary}));
    Ok(json!({
        "subject": message.subject,
        "normalized_subject": message.normalized_subject,
        "date": message.date,
        "message_id": message.message_id,
        "in_reply_to": message.in_reply_to,
        "references": message.references,
        "from": addresses(&message.from),
        "to": addresses(&message.to),
        "cc": addresses(&message.cc),
        "body": {"preferred": preferred, "text": message.body.text, "html": message.body.html},
        "attachments": attachments,
        "inline_parts": inline_parts,
        "attached_messages": attached_messages,
        "calendar": calendar,
        "html_findings": findings,
        "defects": message.defects,
        "warnings": message.warnings,
    }))
}

fn items(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn field<'a>(list: &'a Value, key: &str) -> Vec<&'a Value> {
    items(list).iter().map(|item| &item[key]).collect()
}

pub fn conformance_errors(summary: &Value, expect: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let body = &summary["body"];
    let clean = json!({"dangerous": {}, "remote_resources": 0, "tracking_pixels": 0, "mismatched_links": []});
    let findings = match &summary["html_findings"] {
        Value::Null => &clean,
        found => found,
    };
    let Some(expect) = expect.as_object() else {
        return vec!["the expect block is not an object".to_string()];
    };
    for (key, want) in expect {
        let mut check = |ok: bool, got: &dyn std::fmt::Debug| {
            if !ok {
                errors.push(format!("{key}: got {got:?}, want {want}"));
            }
        };
        match key.as_str() {
            "subject" | "normalized_subject" | "date" | "message_id" | "in_reply_to"
            | "references" | "from" | "calendar" => {
                check(&summary[key] == want, &summary[key]);
            }
            "to" | "cc" => {
                let got = field(&summary[key], "address");
                check(got.iter().copied().eq(items(want)), &got);
            }
            "body_preferred" => check(&body["preferred"] == want, &body["preferred"]),
            "text_contains" | "html_contains" => {
                let part = if key == "text_contains" {
                    "text"
                } else {
                    "html"
                };
                let text = body[part].as_str().unwrap_or("");
                for s in items(want) {
                    if !s.as_str().is_some_and(|s| text.contains(s)) {
                        errors.push(format!("{part} body lacks {s}"));
                    }
                }
            }
            "attachments" => {
                let got = items(&summary["attachments"]);
                check(got.len() == items(want).len(), &got);
                for (g, w) in got.iter().zip(items(want)) {
                    for (k, v) in w.as_object().into_iter().flatten() {
                        if &g[k] != v {
                            errors.push(format!("attachment {k}: got {}, want {v}", g[k]));
                        }
                    }
                }
            }
            "inline_parts" => {
                let got = field(&summary["inline_parts"], "content_id");
                check(got.iter().copied().eq(items(want)), &got);
            }
            "attached_message_subjects" => {
                let got = field(&summary["attached_messages"], "subject");
                check(got.iter().copied().eq(items(want)), &got);
            }
            "html_dangerous_at_least" => {
                let found = &findings["dangerous"];
                let all = items(want)
                    .iter()
                    .all(|w| w.as_str().is_some_and(|w| found.get(w).is_some()));
                check(all, found);
            }
            "html_dangerous_none" => {
                let found = &findings["dangerous"];
                check(found.as_object().is_none_or(|o| o.is_empty()), found);
            }
            "remote_resources" | "tracking_pixels" => {
                check(&findings[key] == want, &findings[key]);
            }
            "mismatched_links_min" => {
                let got = items(&findings["mismatched_links"]).len();
                check(want.as_u64().is_some_and(|min| got as u64 >= min), &got);
            }
            "defects_include" => {
                let got = items(&summary["defects"]);
                check(items(want).iter().all(|w| got.contains(w)), &got);
            }
            "warnings_include" => {
                let joined = items(&summary["warnings"])
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" | ");
                for s in items(want) {
                    if !s.as_str().is_some_and(|s| joined.contains(s)) {
                        errors.push(format!("warning {s} not raised (got {joined:?})"));
                    }
                }
            }
            _ => errors.push(format!("unknown expectation key {key:?}")),
        }
    }
    errors
}

/// Runs every fixture of `fixtures/email/manifest.json` through `parse`.
pub fn run(pending: &[&str], parse: &dyn Fn(&[u8]) -> Result<Value, NotImplemented>) -> Report {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/email");
    let manifest = std::fs::read_to_string(dir.join("manifest.json")).expect("manifest.json");
    let manifest: Value = serde_json::from_str(&manifest).expect("manifest.json is JSON");
    let mut report = Report::default();
    for fixture in items(&manifest["fixtures"]) {
        let file = fixture["file"].as_str().expect("fixture file").to_string();
        let raw = std::fs::read(dir.join(&file)).expect("fixture");
        let errors = match parse(&raw) {
            Ok(summary) => conformance_errors(&summary, &fixture["expect"]),
            Err(NotImplemented) => vec!["not implemented".to_string()],
        };
        if errors.is_empty() {
            report.passed.push(file);
        } else if pending.contains(&file.as_str()) {
            report.pending.push(file);
        } else {
            report.failed.push((file, errors));
        }
    }
    report
}
