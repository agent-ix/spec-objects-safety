//! Only a control in force mitigates or is assumed (FR-012).

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::trace;
use support::{copy_tree, fixtures, module_args, quire, root, scratch, validate};

/// Each finding of FR-012 the valid corpus draws when its one control stops
/// counting, by check and document. HAZ-001 and FM-001 are not here: the
/// corpus mitigates them with NFRs as well.
const DEPENDENTS: [(&str, &str); 3] = [
    ("unmitigated-hazard", "HAZ-002.md"),
    ("unmitigated-failure-mode", "FM-002.md"),
    ("post-control-without-control", "EST-002.md"),
];

const CURRENT: &str = "validity_interval: {start: \"2000-01-01T00:00:00Z\"}\n";

/// Add frontmatter keys to a control document.
fn state(control: &Path, keys: &str) {
    let text = fs::read_to_string(control).expect("control");
    let changed = text.replacen("object: control\n", &format!("object: control\n{keys}"), 1);
    assert!(text.contains("object: control\n"));
    fs::write(control, changed).expect("write control");
}

/// The finding lines of the three checks over `corpus`.
fn findings(corpus: &Path) -> Vec<String> {
    let lines = validate(corpus).lines;
    // A dropped relation reports nothing, which would read as mitigated.
    assert!(
        !lines
            .iter()
            .any(|line| line.contains("spec-objects-safety") && line.contains("dropped")),
        "{lines:#?}"
    );
    lines
        .into_iter()
        .filter(|line| {
            DEPENDENTS
                .iter()
                .any(|(check, _)| line.trim_end().ends_with(&format!("[{check}]")))
        })
        .collect()
}

/// The valid corpus with `keys` on CTRL-001, its only control.
fn corpus_with(name: &str, keys: &str) -> PathBuf {
    let corpus = scratch(name);
    copy_tree(&fixtures().join("valid"), &corpus);
    state(&corpus.join("spec/CTRL-001.md"), keys);
    corpus
}

fn assert_left_out(name: &str, keys: &str, reason: &str) {
    let corpus = corpus_with(name, keys);
    let found = findings(&corpus);
    assert_eq!(found.len(), DEPENDENTS.len(), "{name}: {found:#?}");
    for (check, document) in DEPENDENTS {
        let matching: Vec<&String> = found
            .iter()
            .filter(|line| line.contains(document) && line.ends_with(&format!("[{check}]")))
            .collect();
        assert_eq!(matching.len(), 1, "{name}: {check} {document}: {found:#?}");
        assert!(
            matching[0].contains("'CTRL-001'") && matching[0].contains(reason),
            "{name}: {matching:#?}"
        );
    }
    let _ = fs::remove_dir_all(&corpus);
}

#[test]
#[trace("FR-012-AC-1")]
fn a_rejected_control_mitigates_nothing() {
    assert_left_out("rejected", "status: Rejected\n", "status holds 'Rejected'");
}

#[test]
#[trace("FR-012-AC-2")]
fn an_expired_or_not_yet_valid_control_mitigates_nothing() {
    assert_left_out(
        "expired",
        "validity_interval: {start: \"2000-01-01T00:00:00Z\", end: \"2001-01-01T00:00:00Z\"}\n",
        "validity_interval expired",
    );
    assert_left_out(
        "future",
        "validity_interval: {start: \"2999-01-01T00:00:00Z\"}\n",
        "validity_interval not yet valid",
    );
}

#[test]
#[trace("FR-012-AC-3")]
fn a_control_in_force_mitigates() {
    for (name, keys) in [
        ("unstated", String::new()),
        ("approved", format!("status: approved\n{CURRENT}")),
    ] {
        let corpus = corpus_with(name, &keys);
        let found = findings(&corpus);
        assert!(found.is_empty(), "{name}: {found:#?}");
        let _ = fs::remove_dir_all(&corpus);
    }
}

/// CTRL-002 copies CTRL-001, with the same edges, and is rejected.
#[test]
#[trace("FR-012-AC-4")]
fn a_control_in_force_beside_a_rejected_one_is_enough() {
    let corpus = corpus_with("beside", CURRENT);
    let valid = fixtures().join("valid/spec");
    let control = fs::read_to_string(valid.join("CTRL-001.md")).expect("CTRL-001");
    let second = corpus.join("spec/CTRL-002.md");
    fs::write(&second, control.replace("CTRL-001", "CTRL-002")).expect("write CTRL-002");
    state(&second, "status: rejected\n");
    let estimate = corpus.join("spec/EST-002.md");
    let text = fs::read_to_string(&estimate).expect("EST-002");
    let assumed = "  - target: CTRL-001\n    type: assumes\n";
    let changed = text.replacen(
        assumed,
        &format!("{assumed}{}", assumed.replace("CTRL-001", "CTRL-002")),
        1,
    );
    assert_ne!(changed, text);
    fs::write(&estimate, changed).expect("write EST-002");
    let found = findings(&corpus);
    assert!(found.is_empty(), "{found:#?}");
    let _ = fs::remove_dir_all(&corpus);
}

/// HAZ-001 is left with NFR-101 as its only mitigator.
#[test]
#[trace("FR-012-AC-5")]
fn a_rejected_nfr_mitigates_nothing() {
    let corpus = corpus_with("rejected-nfr", CURRENT);
    let control = corpus.join("spec/CTRL-001.md");
    let text = fs::read_to_string(&control).expect("CTRL-001");
    let changed = text.replacen("  - target: HAZ-001\n    type: mitigates\n", "", 1);
    assert_ne!(changed, text);
    fs::write(&control, changed).expect("write CTRL-001");
    let found = findings(&corpus);
    assert!(found.is_empty(), "{found:#?}");
    let nfr = corpus.join("spec/NFR-101.md");
    let text = fs::read_to_string(&nfr).expect("NFR-101");
    let changed = text.replacen("type: NFR\n", "type: NFR\nstatus: rejected\n", 1);
    assert_ne!(changed, text);
    fs::write(&nfr, changed).expect("write NFR-101");
    let found = findings(&corpus);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].contains("HAZ-001.md")
            && found[0].ends_with("[unmitigated-hazard]")
            && found[0].contains("'NFR-101'")
            && found[0].contains("status holds 'rejected'"),
        "{found:#?}"
    );
    let _ = fs::remove_dir_all(&corpus);
}

#[test]
#[trace("FR-012-AC-6")]
fn the_manifest_requires_the_security_module() {
    let manifest = fs::read_to_string(root().join("spec_objects_safety/manifest.yaml"))
        .expect("manifest.yaml");
    assert!(
        manifest
            .contains("\ndepends_on:\n- name: spec-objects-security\n  version_range: ^0.3.0\n"),
        "manifest.yaml does not require spec-objects-security ^0.3.0"
    );
}

/// The corpus run again with a copy of the Security module whose control
/// declares no `status`, as in the releases up to 0.30.0.
#[test]
#[trace("FR-012-AC-7")]
fn a_security_module_without_control_status_is_refused() {
    let dir = scratch("old-security");
    let mut args = module_args();
    let installed = args
        .iter_mut()
        .find(|arg| arg.ends_with("spec-objects-security"))
        .expect("the Security module");
    let old = dir.join("spec-objects-security");
    copy_tree(Path::new(installed), &old);
    *installed = old.display().to_string();
    let schema = old.join("schemas/ControlFrontmatter.json");
    let text = fs::read_to_string(&schema).expect("ControlFrontmatter.json");
    let mut json: serde_json::Value = serde_json::from_str(&text).expect("schema JSON");
    assert!(
        json["properties"]
            .as_object_mut()
            .and_then(|properties| properties.remove("status"))
            .is_some()
    );
    fs::write(&schema, json.to_string()).expect("write schema");

    let output = Command::new(quire())
        .args(["validate", "--okf", "--strict"])
        .args(&args)
        .arg("--repo")
        .arg(format!(
            "example-org/example-kb={}",
            fixtures().join("valid").display()
        ))
        .output()
        .expect("run quire");
    let _ = fs::remove_dir_all(&dir);
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!output.status.success(), "{text}");
    for relation in ["hazard-has-mitigation", "failure-mode-has-mitigation"] {
        assert!(
            text.lines().any(|line| line.starts_with("error:")
                && line.contains("declared-model-dropped")
                && line.contains(relation)),
            "{relation}: {text}"
        );
    }
}
