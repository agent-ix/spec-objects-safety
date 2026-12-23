//! Validate the fixture corpus with Quire under `--strict`.
//!
//! - `tests/fixtures/valid` must pass. The only findings allowed are the
//!   bundle-level findings a corpus without requirement documents raises.
//! - Each `tests/fixtures/invalid/<case>` overlays its files on the valid
//!   corpus and must fail with every diagnostic named in
//!   `expected-diagnostic.txt` (one per line), reported against one of the
//!   case's own files.

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use ix_trace_rs::trace;
use support::{copy_tree, corpus_findings, files, fixtures, scratch, validate};

#[trace("TC-118", "FR-011-AC-3")]
#[test]
fn valid_corpus_passes_strict_validation() {
    let valid = fixtures().join("valid");
    let findings = corpus_findings(&validate(&valid).lines, &valid);
    assert!(
        findings.is_empty(),
        "valid corpus raised:\n{}",
        findings.join("\n")
    );
}

#[trace("TC-119", "FR-011-AC-4")]
#[test]
fn each_invalid_case_raises_its_diagnostic() {
    let valid = fixtures().join("valid");
    let Ok(entries) = fs::read_dir(fixtures().join("invalid")) else {
        return;
    };
    let mut cases: Vec<PathBuf> = entries.map(|e| e.expect("case").path()).collect();
    cases.sort();
    let mut failures = Vec::new();
    for case in cases {
        let name = case
            .file_name()
            .expect("case name")
            .to_string_lossy()
            .into_owned();
        let expected: Vec<String> = fs::read_to_string(case.join("expected-diagnostic.txt"))
            .unwrap_or_else(|e| panic!("invalid/{name}/expected-diagnostic.txt: {e}"))
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        let changed: Vec<PathBuf> = files(&case)
            .into_iter()
            .filter(|path| path != Path::new("expected-diagnostic.txt"))
            .collect();
        let dir = scratch(&name);
        copy_tree(&valid, &dir);
        copy_tree(&case, &dir);
        let outcome = validate(&dir);
        let findings = corpus_findings(&outcome.lines, &dir);
        let on_changed: Vec<&String> = findings
            .iter()
            .filter(|line| {
                changed
                    .iter()
                    .any(|path| line.contains(&dir.join(path).display().to_string()))
            })
            .collect();
        let missing: Vec<&String> = expected
            .iter()
            .filter(|want| !on_changed.iter().any(|line| line.contains(want.as_str())))
            .collect();
        if outcome.success || !missing.is_empty() {
            failures.push(format!(
                "invalid/{name}: expected {missing:?} (exit ok: {})\n  {}",
                outcome.success,
                findings.join("\n  ")
            ));
        }
        let _ = fs::remove_dir_all(&dir);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Remove the one edge of type `verb` to `CTRL-001` from a document.
fn drop_edge(document: &Path, verb: &str) {
    let edge = format!(
        "relationships:\n  - target: ix://example-org/example-kb/CTRL-001\n    type: {verb}\n"
    );
    let text = fs::read_to_string(document).expect("document");
    assert!(
        text.contains(&edge),
        "{} has no {verb} edge",
        document.display()
    );
    fs::write(document, text.replace(&edge, "")).expect("write document");
}

#[trace("FR-302-AC-4")]
#[test]
fn an_inspections_record_satisfies_each_verification_check() {
    let record = fs::read_to_string(fixtures().join("retained-evidence/inspections.md"))
        .expect("inspection record");
    for (verb, test_document, check) in [
        (
            "verifies_implementation",
            "IT-101.md",
            "[control-without-implementation-verification]",
        ),
        (
            "verifies_effectiveness",
            "TC-101.md",
            "[control-without-effectiveness-verification]",
        ),
    ] {
        let dir = scratch(&format!("retained-{verb}"));
        copy_tree(&fixtures().join("valid"), &dir);
        // The record is then the only source of this verb for the control.
        drop_edge(&dir.join("spec").join(test_document), verb);
        let evidence = dir.join("spec/evidence/inspections.md");
        fs::create_dir_all(evidence.parent().expect("parent")).expect("evidence dir");
        fs::write(&evidence, record.replace("verifies_implementation", verb)).expect("record");

        let findings = corpus_findings(&validate(&dir).lines, &dir);
        assert!(
            findings.is_empty(),
            "{verb} from the record raised:\n{}",
            findings.join("\n")
        );

        drop_edge(&evidence, verb);
        let findings = corpus_findings(&validate(&dir).lines, &dir);
        assert!(
            findings.len() == 1
                && findings[0].contains("CTRL-001.md")
                && findings[0].ends_with(check),
            "without the {verb} edge, expected only {check}:\n{}",
            findings.join("\n")
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
