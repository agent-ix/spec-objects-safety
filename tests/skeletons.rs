//! The shipped skeletons against this module, each checked alone.
//!
//! - A skeleton a person writes from validates with no error: warnings that
//!   only a corpus resolves (unchecked OCL) are allowed; the valid corpus
//!   carries the same declarations, with `filament` clauses, under `--strict`.
//! - Every shipped skeleton validates as an executable starting document.
//!   Judgement and decision examples are explicitly identified as fictional
//!   and must be replaced before use; the valid corpus contains separate
//!   scenario evidence.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use support::{module_args, quire, root};

fn skeletons_dir() -> PathBuf {
    root().join("spec_objects_safety").join("skeletons")
}

/// The `semantic.exports` list of the manifest.
fn exports() -> Vec<String> {
    let manifest =
        fs::read_to_string(root().join("spec_objects_safety/manifest.yaml")).expect("manifest");
    manifest
        .lines()
        .skip_while(|line| line.trim() != "exports:")
        .skip(1)
        .take_while(|line| line.trim_start().starts_with("- "))
        .map(|line| line.trim_start()[2..].trim().to_string())
        .collect()
}

/// `(exit ok, error lines about the skeleton)` from `quire validate`.
fn validate(skeleton: &Path) -> (bool, Vec<String>) {
    let output = Command::new(quire())
        .arg("validate")
        .args(module_args())
        .arg(skeleton)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let path = skeleton.display().to_string();
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let errors = text
        .lines()
        .filter(|line| line.contains(&path) && !line.starts_with("warning:"))
        .map(str::to_string)
        .collect();
    (output.status.success(), errors)
}

/// Implements: FR-005-AC-1, FR-001-AC-4, FR-201-AC-2, FR-401-AC-5.
#[test]
fn every_skeleton_a_person_writes_from_validates_with_no_error() {
    let dir = skeletons_dir();
    let exported = exports();
    assert_eq!(exported.len(), 12, "{exported:?}");
    for name in &exported {
        assert!(
            dir.join(format!("{name}.md")).is_file(),
            "no skeleton for {name}"
        );
    }
    let mut skeletons: Vec<_> = fs::read_dir(&dir)
        .expect("skeletons dir")
        .map(|entry| entry.expect("skeleton").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    skeletons.sort();
    let mut failures = Vec::new();
    for skeleton in skeletons {
        let name = skeleton
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        let (success, errors) = validate(&skeleton);
        if !success || !errors.is_empty() {
            failures.push(format!("{name}:\n  {}", errors.join("\n  ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Implements: FR-005-AC-1, FR-101-AC-6, FR-103-AC-5, FR-203-AC-7,
/// FR-108-AC-2, FR-108-AC-3, FR-109-AC-2, FR-109-AC-3.
#[test]
fn every_judgement_skeleton_validates_as_shipped() {
    let mut failures = Vec::new();
    for name in [
        "acceptability_policy",
        "risk_estimate",
        "residual_risk",
        "benefit_risk",
        "overall_residual_risk_evaluation",
        "risk_management_plan",
        "risk_management_review",
    ] {
        let (success, errors) = validate(&skeletons_dir().join(format!("{name}.md")));
        if !success || !errors.is_empty() {
            failures.push(format!("{name}: {}", errors.join("; ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
