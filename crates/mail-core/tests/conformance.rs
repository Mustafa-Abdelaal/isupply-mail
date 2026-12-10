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
