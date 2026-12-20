//! What Quire does with this module's manifest beyond one corpus run: a
//! `semantic` block the contract forbids is refused at load, naming the fault;
//! the completeness relations are advisory and tunable one check at a time;
//! repeated runs agree; a mitigation target in another repository counts only
//! when that repository is loaded; and the advisory lint rules flag a value
//! outside their vocabulary.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use support::{copy_tree, fixtures, module_args, quire, root, scratch};

const MODULE_DIR: &str = "spec_objects_safety";

fn run(command: &mut Command) -> (bool, String) {
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    (output.status.success(), text)
}

/// `quire validate --okf` (not strict) over one corpus, with `extra` flags.
fn validate(corpus: &Path, extra: &[&str]) -> (bool, String) {
    run(Command::new(quire())
        .args(["validate", "--okf"])
        .args(extra)
        .args(module_args())
        .arg("--repo")
        .arg(format!("example-org/example-kb={}", corpus.display())))
}

/// Validate the valid corpus with a copy of this module whose manifest has
/// `from` replaced by `to` (nothing replaced when they are equal).
fn validate_with_manifest(label: &str, from: &str, to: &str) -> (bool, String) {
    let dir = scratch(label);
    let module = dir.join(MODULE_DIR);
    copy_tree(&root().join(MODULE_DIR), &module);
    let manifest = module.join("manifest.yaml");
    let text = fs::read_to_string(&manifest).expect("manifest");
    let changed = text.replacen(from, to, 1);
    assert!(from == to || changed != text, "{label}: nothing replaced");
    fs::write(&manifest, changed).expect("write manifest");
    let own = root().join(MODULE_DIR).display().to_string();
    let mut args = module_args();
    for arg in &mut args {
        if *arg == own {
            *arg = module.display().to_string();
        }
    }
    let result = run(Command::new(quire())
        .args(["validate", "--okf", "--strict"])
        .args(args)
        .arg("--repo")
        .arg(format!(
            "example-org/example-kb={}",
            fixtures().join("valid").display()
        )));
    let _ = fs::remove_dir_all(&dir);
    result
}

/// Implements: FR-003-AC-6, FR-003-CON-1.
#[test]
fn a_semantic_block_the_contract_forbids_is_refused_at_load_naming_it() {
    let (_, control) = validate_with_manifest("control", "", "");
    assert!(!control.contains("module load failed"), "{control}");
    let mut failures = Vec::new();
    for (label, from, to, expected) in [
        (
            "unknown-key",
            "\n  contract_version: 1.0.0\n",
            "\n  contract_version: 1.0.0\n  foo: bar\n",
            "semantic.unknown-key: semantic: unknown key(s) foo",
        ),
        (
            "bad-package",
            "\n  package: agent-ix/spec-objects-safety\n",
            "\n  package: ix://agent-ix/x\n",
            "semantic.invalid-package: semantic.package: package \"ix://agent-ix/x\" is not <org>/<repo>",
        ),
        (
            "unregistered-target",
            "\n  targets: [json-schema, markdown]\n",
            "\n  targets: [go]\n",
            "semantic.unknown-target: semantic.targets.0: target \"go\" is outside the embedded target registry",
        ),
    ] {
        let (success, output) = validate_with_manifest(label, from, to);
        if success || !output.contains("module load failed") || !output.contains(expected) {
            failures.push(format!("{label}: {output}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Each check, with the invalid case whose document draws it.
const CHECKS: [(&str, &str); 6] = [
    ("unmitigated-hazard", "hazard-unmitigated"),
    ("hazard-without-situation", "hazard-without-situation"),
    ("unmitigated-failure-mode", "failure_mode-unmitigated"),
    ("unjustified-safety-nfr", "safety-nfr-without-mitigates"),
    (
        "post-control-without-control",
        "post-control-estimate-without-control",
    ),
    (
        "residual-risk-without-estimate",
        "residual_risk-without-estimate",
    ),
];

/// The finding lines a run reports for one check.
fn lines<'a>(output: &'a str, check: &str) -> Vec<&'a str> {
    let tag = format!("[{check}]");
    output
        .lines()
        .filter(|line| line.trim_end().ends_with(&tag))
        .collect()
}

/// Implements: NFR-300-M-2, NFR-300-M-4, FR-008-AC-5, FR-009-AC-5, FR-103-AC-4,
/// FR-204-AC-8, FR-301-AC-7.
#[test]
fn completeness_findings_are_advisory_deterministic_and_tunable_one_by_one() {
    let corpus = scratch("tunable");
    copy_tree(&fixtures().join("valid"), &corpus);
    for (_, case) in CHECKS {
        let dir = fixtures().join("invalid").join(case);
        for entry in fs::read_dir(dir.join("spec")).expect("case spec/") {
            let path = entry.expect("entry").path();
            fs::copy(
                &path,
                corpus.join("spec").join(path.file_name().expect("name")),
            )
            .expect("copy case file");
        }
    }

    let (success, output) = validate(&corpus, &[]);
    assert!(success, "a completeness finding failed the run:\n{output}");
    for (check, _) in CHECKS {
        let found = lines(&output, check);
        assert!(!found.is_empty(), "{check} not reported:\n{output}");
        assert!(
            found.iter().all(|line| line.starts_with("warning:")),
            "{check} is not a warning by default: {found:?}"
        );
    }
    let (_, again) = validate(&corpus, &[]);
    assert_eq!(output, again, "two runs over one bundle disagree");

    let mut failures = Vec::new();
    for (check, _) in CHECKS {
        let flag = format!("trace:{check}=error");
        let (success, output) = validate(&corpus, &["--severity", &flag]);
        if success {
            failures.push(format!("{flag}: the run passed"));
        }
        for (other, _) in CHECKS {
            let escalated = lines(&output, other)
                .iter()
                .any(|line| !line.starts_with("warning:"));
            if escalated != (other == check) {
                failures.push(format!("{flag}: {other} escalated = {escalated}"));
            }
        }
    }
    let _ = fs::remove_dir_all(&corpus);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn lint(document: &Path) -> String {
    run(Command::new(quire())
        .arg("lint")
        .arg("--module")
        .arg(root().join(MODULE_DIR))
        .arg(document))
    .1
}

/// Implements: FR-004-AC-12.
#[test]
fn each_scored_column_lint_rule_flags_a_value_outside_its_vocabulary() {
    let dir = scratch("lint");
    let mut failures = Vec::new();
    for (document, from, to, rule) in [
        (
            "HAZ-001.md",
            "| critical | remote |",
            "| severe | remote |",
            "hazard-severity",
        ),
        (
            "HAZ-001.md",
            "| critical | remote |",
            "| critical | sometimes |",
            "hazard-likelihood",
        ),
        (
            "FM-001.md",
            "overruns its budget. | direct |",
            "overruns its budget. | visual |",
            "failure-mode-detection",
        ),
    ] {
        let source = fixtures().join("valid/spec").join(document);
        if lint(&source).contains(rule) {
            failures.push(format!("{rule}: flags the valid {document}"));
        }
        let text = fs::read_to_string(&source).expect("document");
        let changed = text.replacen(from, to, 1);
        assert_ne!(changed, text, "{rule}");
        let bad = dir.join(document);
        fs::write(&bad, changed).expect("write");
        let findings = lint(&bad);
        if !findings.contains(&format!("warning: {rule}: ")) {
            failures.push(format!("{rule}: not reported\n{findings}"));
        }
    }
    let _ = fs::remove_dir_all(&dir);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Implements: FR-009-AC-7, FR-009-AC-9.
#[test]
fn a_cross_repository_mitigation_target_counts_only_when_its_repository_is_loaded() {
    let dir = scratch("cross-repo");
    let kb = dir.join("kb");
    let hazards = dir.join("hazards");
    copy_tree(&fixtures().join("valid"), &kb);
    let nfr = fs::read_to_string(fixtures().join("valid/spec/NFR-102.md")).expect("NFR-102");
    let nfr = nfr.replace("NFR-102", "NFR-801").replace(
        "ix://example-org/example-kb/FM-001",
        "ix://example-org/hazards/HAZ-801",
    );
    assert!(nfr.contains("ix://example-org/hazards/HAZ-801"));
    fs::write(kb.join("spec/NFR-801.md"), nfr).expect("write NFR-801");
    let hazard = fs::read_to_string(fixtures().join("valid/spec/HAZ-001.md")).expect("HAZ-001");
    fs::create_dir_all(hazards.join("spec")).expect("hazards/spec");
    fs::write(
        hazards.join("spec/HAZ-801.md"),
        hazard.replace("HAZ-001", "HAZ-801"),
    )
    .expect("write HAZ-801");

    let repo = |name: &str, path: &Path| format!("example-org/{name}={}", path.display());
    let (_, both) = run(Command::new(quire())
        .args(["validate", "--okf"])
        .args(module_args())
        .arg("--repo")
        .arg(repo("example-kb", &kb))
        .arg("--repo")
        .arg(repo("hazards", &hazards)));
    let (_, alone) = run(Command::new(quire())
        .args(["validate", "--okf"])
        .args(module_args())
        .arg("--repo")
        .arg(repo("example-kb", &kb)));
    let _ = fs::remove_dir_all(&dir);
    let nfr_findings = |output: &str| -> Vec<String> {
        lines(output, "unjustified-safety-nfr")
            .into_iter()
            .filter(|line| line.contains("NFR-801"))
            .map(str::to_string)
            .collect()
    };
    assert!(nfr_findings(&both).is_empty(), "{both}");
    assert_eq!(nfr_findings(&alone).len(), 1, "{alone}");
}
