//! The conformance runner (docs/wayfinder/v1/tickets/02-test-harness.md).

#[path = "support/conformance.rs"]
mod conformance;

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use conformance::{NotImplemented, PENDING, conformance_errors, run, summarize};
use serde_json::{Value, json};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn manifest_files() -> Vec<String> {
    let text = std::fs::read_to_string(repo().join("fixtures/email/manifest.json")).unwrap();
    let manifest: Value = serde_json::from_str(&text).unwrap();
    let mut files: Vec<String> = manifest["fixtures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["file"].as_str().unwrap().to_string())
        .collect();
    files.sort();
    files
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

/// The Python reference parser, so the runner can be proven before the Rust parser exists.
fn reference_parser(raw: &[u8]) -> Result<Value, NotImplemented> {
    let default = if cfg!(windows) { "python" } else { "python3" };
    let python = std::env::var("PYTHON").unwrap_or_else(|_| default.to_string());
    let script = "import sys, json; sys.path.insert(0, 'scripts/tests'); import _support as S; \
                  raw = sys.stdin.buffer.read(); \
                  print(json.dumps(S.emaillib.summarize(S.emaillib.parse_bytes(raw), raw)))";
    let mut child = Command::new(python)
        .args(["-B", "-c", script])
        .current_dir(repo())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("python");
    child.stdin.take().unwrap().write_all(raw).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "reference parser failed");
    Ok(serde_json::from_slice(&out.stdout).unwrap())
}

fn summary() -> Value {
    json!({
        "subject": "Re: Hi",
        "normalized_subject": "Hi",
        "date": "2026-01-02T03:04:05+00:00",
        "message_id": "<a@example.com>",
        "in_reply_to": null,
        "references": ["<r@example.com>"],
        "from": [{"name": "A", "address": "a@example.com"}],
        "to": [{"name": "B", "address": "b@example.com"}],
        "cc": [],
        "body": {"preferred": "html", "text": "alpha beta", "html": null},
        "attachments": [{"filename": "a.pdf", "content_type": "application/pdf"}],
        "inline_parts": [{"content_id": "logo"}],
        "attached_messages": [{"subject": "inner"}],
        "calendar": null,
        "html_findings": {
            "dangerous": {"script": 1},
            "remote_resources": 2,
            "tracking_pixels": 1,
            "mismatched_links": [{}]
        },
        "defects": ["MissingBoundary"],
        "warnings": ["suspicious filename here"]
    })
}

// T02-AC1
#[test]
fn t02_ac1_matching_expectations_give_no_errors() {
    let expect = json!({
        "subject": "Re: Hi",
        "normalized_subject": "Hi",
        "date": "2026-01-02T03:04:05+00:00",
        "message_id": "<a@example.com>",
        "in_reply_to": null,
        "references": ["<r@example.com>"],
        "from": [{"name": "A", "address": "a@example.com"}],
        "to": ["b@example.com"],
        "cc": [],
        "body_preferred": "html",
        "text_contains": ["alpha", "beta"],
        "html_contains": [],
        "attachments": [{"filename": "a.pdf", "missing_key": null}],
        "inline_parts": ["logo"],
        "attached_message_subjects": ["inner"],
        "calendar": null,
        "html_dangerous_at_least": ["script"],
        "remote_resources": 2,
        "tracking_pixels": 1,
        "mismatched_links_min": 1,
        "defects_include": ["MissingBoundary"],
        "warnings_include": ["suspicious filename"]
    });
    assert_eq!(
        conformance_errors(&summary(), &expect),
        Vec::<String>::new()
    );
}

// T02-AC1
#[test]
fn t02_ac1_each_mismatch_is_reported_like_the_python_checker() {
    // (expect block, number of errors `_support.py::conformance_errors` returns for it)
    let cases = [
        (json!({"subject": "Hi"}), 1),
        (json!({"normalized_subject": "x"}), 1),
        (json!({"date": "x"}), 1),
        (json!({"message_id": "x"}), 1),
        (json!({"in_reply_to": "x"}), 1),
        (json!({"references": []}), 1),
        (json!({"from": []}), 1),
        (json!({"to": ["a@example.com"]}), 1),
        (json!({"cc": ["a@example.com"]}), 1),
        (json!({"body_preferred": "text"}), 1),
        (json!({"text_contains": ["alpha", "gamma", "delta"]}), 2),
        (json!({"html_contains": ["alpha"]}), 1),
        (json!({"attachments": []}), 1),
        (
            json!({"attachments": [{"filename": "b.pdf", "content_type": "text/plain"}]}),
            2,
        ),
        (
            json!({"attachments": [{"filename": "b.pdf"}, {"filename": "c"}]}),
            2,
        ),
        (json!({"inline_parts": []}), 1),
        (json!({"attached_message_subjects": ["other"]}), 1),
        (json!({"calendar": {"method": "REQUEST"}}), 1),
        (json!({"html_dangerous_at_least": ["script", "iframe"]}), 1),
        (json!({"html_dangerous_none": true}), 1),
        (json!({"remote_resources": 0}), 1),
        (json!({"tracking_pixels": 0}), 1),
        (json!({"mismatched_links_min": 2}), 1),
        (json!({"defects_include": ["Other"]}), 1),
        (json!({"warnings_include": ["nope", "never"]}), 2),
        (json!({"no_such_key": 1}), 1),
    ];
    for (expect, count) in cases {
        let errors = conformance_errors(&summary(), &expect);
        assert_eq!(errors.len(), count, "{expect}: {errors:?}");
    }
}

// T02-AC1
#[test]
fn t02_ac1_absent_html_findings_count_as_clean() {
    let mut s = summary();
    s["html_findings"] = Value::Null;
    let clean = json!({
        "html_dangerous_none": true,
        "remote_resources": 0,
        "tracking_pixels": 0,
        "mismatched_links_min": 0
    });
    assert_eq!(conformance_errors(&s, &clean), Vec::<String>::new());
}

// T02-AC1
#[test]
fn t02_ac1_the_runner_reads_the_whole_manifest_and_agrees_with_the_reference_parser() {
    let report = run(&[], &reference_parser);
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert!(report.pending.is_empty(), "{:?}", report.pending);
    assert_eq!(sorted(report.passed), manifest_files());
}

// T02-AC1
#[test]
fn t02_ac1_a_missing_parser_fails_unless_the_fixture_is_listed_as_pending() {
    let stub = |_: &[u8]| -> Result<Value, NotImplemented> { Err(NotImplemented) };
    let files = manifest_files();

    let unlisted = run(&[], &stub);
    assert_eq!(unlisted.failed.len(), files.len());

    let listed: Vec<&str> = files.iter().map(String::as_str).collect();
    let report = run(&listed, &stub);
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert!(report.passed.is_empty());
    let text = report.to_string();
    assert!(text.to_lowercase().contains("pending"), "{text}");
    for file in &files {
        assert!(
            text.contains(file.as_str()),
            "{file} is not reported: {text}"
        );
    }
    assert_eq!(sorted(report.pending), files);
}

// T02-AC1
#[test]
fn t02_ac1_a_wrong_summary_fails_only_the_fixtures_not_listed_as_pending() {
    let wrong = |_: &[u8]| -> Result<Value, NotImplemented> { Ok(summary()) };
    let files = manifest_files();
    let report = run(&[files[0].as_str()], &wrong);
    assert_eq!(report.pending, vec![files[0].clone()]);
    let failed = sorted(report.failed.into_iter().map(|(f, _)| f).collect());
    assert_eq!(failed, files[1..].to_vec());
}

// T02-AC1
#[test]
fn t02_ac1_the_corpus_passes_apart_from_the_pending_list() {
    let report = run(PENDING, &summarize);
    println!("{report}");
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    let files = manifest_files();
    assert_eq!(report.passed.len() + report.pending.len(), files.len());
    for entry in PENDING {
        assert!(
            files.iter().any(|f| f == entry),
            "{entry} is not in the manifest"
        );
    }
}

/// The fields T10-AC1 names, with line endings and trailing blank space of the bodies ignored.
/// Attachment names and sizes are compared separately.
fn parsed_fields(summary: &Value) -> Value {
    let body_text = |part: &str| {
        summary["body"][part]
            .as_str()
            .map(|t| t.replace("\r\n", "\n").trim_end().to_string())
    };
    let list = |key: &str, field: &str| -> Vec<Value> {
        let items = summary[key].as_array().expect("a list");
        items.iter().map(|item| item[field].clone()).collect()
    };
    json!({
        "subject": summary["subject"],
        "normalized_subject": summary["normalized_subject"],
        "date": summary["date"],
        "message_id": summary["message_id"],
        "in_reply_to": summary["in_reply_to"],
        "references": summary["references"],
        "from": summary["from"],
        "to": summary["to"],
        "cc": summary["cc"],
        "preferred": summary["body"]["preferred"],
        "text": body_text("text"),
        "html": body_text("html"),
        "attachment_types": list("attachments", "content_type"),
        "inline_parts": list("inline_parts", "content_id"),
        "attached_messages": list("attached_messages", "subject"),
        "calendar": summary["calendar"],
    })
}

/// Name and size of each attachment. The size of an attached message depends on how it is written
/// back out, so it is not compared.
fn attachment_names_and_sizes(summary: &Value) -> Vec<(Value, Value)> {
    let items = summary["attachments"].as_array().expect("a list");
    items
        .iter()
        .map(|a| {
            let size = if a["content_type"] == "message/rfc822" {
                Value::Null
            } else {
                a["size"].clone()
            };
            (a["filename"].clone(), size)
        })
        .collect()
}

// T10-AC1
#[test]
fn t10_ac1_every_summary_field_of_every_fixture_matches_the_reference_parser() {
    let mut wrong = Vec::new();
    for file in manifest_files() {
        let raw = std::fs::read(repo().join("fixtures/email").join(&file)).unwrap();
        let ours = summarize(&raw).expect("parser");
        let reference = reference_parser(&raw).expect("reference parser");
        let (got, want) = (parsed_fields(&ours), parsed_fields(&reference));
        for (key, value) in want.as_object().unwrap() {
            if &got[key] != value {
                wrong.push(format!("{file} {key}: got {}, want {value}", got[key]));
            }
        }
        // 019 is left out: its names must differ from the raw ones (T10-AC4).
        if file.starts_with("019-") {
            continue;
        }
        let (got, want) = (
            attachment_names_and_sizes(&ours),
            attachment_names_and_sizes(&reference),
        );
        if got != want {
            wrong.push(format!("{file} attachments: got {got:?}, want {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// T10-AC2
#[test]
fn t10_ac2_all_fixtures_pass_the_runner_and_nothing_is_pending() {
    assert!(PENDING.is_empty(), "still pending: {PENDING:?}");
    let report = run(&[], &summarize);
    assert!(report.failed.is_empty(), "{report}");
    assert!(report.passed.len() >= 19, "{report}");
    assert_eq!(sorted(report.passed), manifest_files());
}
