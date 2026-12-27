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

use ix_trace_rs::trace;
use support::{module_args, quire, root, scratch};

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

fn validate_replaced_cell(
    label: &str,
    skeleton_name: &str,
    example: &str,
    placeholder: &str,
) -> (bool, Vec<String>) {
    let dir = scratch(label);
    let source = skeletons_dir().join(format!("{skeleton_name}.md"));
    let text = fs::read_to_string(source).expect("skeleton");
    let changed = text.replacen(example, placeholder, 1);
    assert_ne!(changed, text, "{skeleton_name}: example cell was not found");
    let copy = dir.join(format!("{skeleton_name}.md"));
    fs::write(&copy, changed).expect("write scratch skeleton");
    let outcome = validate(&copy);
    let _ = fs::remove_dir_all(dir);
    outcome
}

#[trace("FR-503-AC-17")]
#[test]
fn role_independence_report_requires_met_and_both_source_links() {
    let (success, errors) = validate_replaced_cell(
        "role-report-not-met",
        "role_independence_report",
        "outcome: met",
        "outcome: not_met",
    );
    assert!(!success, "a non-met report was accepted");
    assert!(!errors.is_empty(), "the invalid outcome had no diagnostic");

    let (success, errors) = validate_replaced_cell(
        "role-report-wrong-link",
        "role_independence_report",
        "target: ix://example/INDEPENDENCE-POLICY-001",
        "target: not-a-semantic-id",
    );
    assert!(!success, "a malformed source reference was accepted");
    assert!(!errors.is_empty(), "the malformed link had no diagnostic");
}

/// Implements: FR-005-AC-1, FR-001-AC-4, FR-201-AC-2, FR-401-AC-5.
/// Trace: FR-110-AC-1.
#[test]
fn every_skeleton_a_person_writes_from_validates_with_no_error() {
    let dir = skeletons_dir();
    let exported = exports();
    assert_eq!(exported.len(), 21, "{exported:?}");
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

#[trace("FR-011-AC-5")]
#[test]
fn the_three_interaction_skeletons_validate_as_shipped() {
    for name in ["use_scenario", "use_error", "usability_evaluation"] {
        let path = skeletons_dir().join(format!("{name}.md"));
        let (success, errors) = validate(&path);
        assert!(success && errors.is_empty(), "{name}: {errors:?}");
    }
}

#[trace("FR-501-AC-1", "FR-502-AC-1", "FR-503-AC-17")]
#[test]
fn the_role_records_and_report_skeletons_validate_as_shipped() {
    for name in [
        "release_roles",
        "independence_policy",
        "role_independence_report",
    ] {
        let (success, errors) = validate(&skeletons_dir().join(format!("{name}.md")));
        assert!(success && errors.is_empty(), "{name}: {errors:?}");
    }
}

/// Implements: FR-005-AC-1, FR-101-AC-6, FR-103-AC-3, FR-203-AC-7,
/// FR-108-AC-2 and FR-109-AC-2.
/// Trace: FR-110-AC-1.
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
        "software_development_plan",
        "configuration_management_plan",
        "design_review",
    ] {
        let (success, errors) = validate(&skeletons_dir().join(format!("{name}.md")));
        if !success || !errors.is_empty() {
            failures.push(format!("{name}: {}", errors.join("; ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Implements FR-110-AC-3: a participant cannot appear without an explicit
/// signed acknowledgement.
/// Trace: FR-110-AC-3.
#[test]
fn design_review_requires_every_participant_to_sign() {
    let (success, errors) = validate_replaced_cell(
        "design-review-signoff",
        "design_review",
        "| Example participant; replace | Example role; replace | yes | accepted_with_actions | yes |",
        "| Example participant; replace | Example role; replace | yes | accepted_with_actions | no |",
    );
    assert!(
        !success,
        "a missing participant sign-off must fail validation"
    );
    assert!(
        errors.iter().any(|line| line.contains("column 'Signed'")),
        "the failure must name the signed column: {errors:?}"
    );
}

/// Implements FR-110-AC-3: independence, decision and sign-off are all
/// mandatory participant values.
/// Trace: FR-110-AC-3.
#[test]
fn design_review_requires_participant_independence_decision_and_signoff() {
    let cases = [
        (
            "independence",
            "| Example participant; replace | Example role; replace | yes | accepted_with_actions | yes |",
            "| Example participant; replace | Example role; replace |  | accepted_with_actions | yes |",
            "column 'Independent'",
        ),
        (
            "decision",
            "| Example participant; replace | Example role; replace | yes | accepted_with_actions | yes |",
            "| Example participant; replace | Example role; replace | yes |  | yes |",
            "column 'Decision'",
        ),
        (
            "signed",
            "| Example participant; replace | Example role; replace | yes | accepted_with_actions | yes |",
            "| Example participant; replace | Example role; replace | yes | accepted_with_actions |  |",
            "column 'Signed'",
        ),
    ];
    for (label, example, placeholder, expected) in cases {
        let (success, errors) = validate_replaced_cell(
            &format!("design-review-{label}-required"),
            "design_review",
            example,
            placeholder,
        );
        assert!(!success, "missing {label} must fail validation");
        assert!(
            errors.iter().any(|line| line.contains(expected)),
            "missing {label} must name its column: {errors:?}"
        );
    }
}

/// Implements FR-110-AC-2: development plan tables reject placeholders with
/// the authored table and column in the diagnostic.
/// Trace: FR-110-AC-2.
#[test]
fn development_plan_placeholder_names_its_table_and_column() {
    let (success, errors) = validate_replaced_cell(
        "development-plan-scope",
        "software_development_plan",
        "Example product; replace",
        "<the planned scope>",
    );
    assert!(!success, "a scope placeholder must fail validation");
    assert!(
        errors.iter().any(|line| line.contains("column 'Scope'")),
        "the failure must name the scope column: {errors:?}"
    );
}

/// Trace: FR-110-AC-2.
#[test]
fn development_plan_rejects_blank_objective_cell() {
    let (success, errors) = validate_replaced_cell(
        "development-plan-objective-blank",
        "software_development_plan",
        "Example only: deliver a reviewed software release",
        "",
    );
    assert!(!success, "a blank objective must fail validation");
    assert!(
        errors
            .iter()
            .any(|line| line.contains("column 'Objective'")),
        "the failure must name the objective column: {errors:?}"
    );
}

/// Implements FR-110-AC-2: configuration-management plan tables reject a
/// placeholder with the authored table and column in the diagnostic.
/// Trace: FR-110-AC-2.
#[test]
fn configuration_management_plan_placeholder_names_its_table_and_column() {
    let (success, errors) = validate_replaced_cell(
        "configuration-plan-baseline",
        "configuration_management_plan",
        "Example baseline; replace",
        "<the baseline>",
    );
    assert!(!success, "a baseline placeholder must fail validation");
    assert!(
        errors.iter().any(|line| line.contains("column 'Baseline'")),
        "the failure must name the baseline column: {errors:?}"
    );
}

/// Trace: FR-110-AC-2.
#[test]
fn configuration_management_plan_rejects_blank_baseline_cell() {
    let (success, errors) = validate_replaced_cell(
        "configuration-plan-baseline-blank",
        "configuration_management_plan",
        "Example baseline; replace",
        "",
    );
    assert!(!success, "a blank baseline must fail validation");
    assert!(
        errors.iter().any(|line| line.contains("column 'Baseline'")),
        "the failure must name the baseline column: {errors:?}"
    );
}

/// Trace: FR-110-AC-2.
#[test]
fn lifecycle_source_id_rejects_blank_and_placeholder_values() {
    for (label, value) in [("blank", ""), ("placeholder", "<source record id>")] {
        let (success, errors) = validate_replaced_cell(
            &format!("lifecycle-source-id-{label}"),
            "software_development_plan",
            "| LIFE-001 | Example development practices source; replace |",
            &format!("| {value} | Example development practices source; replace |"),
        );
        assert!(
            !success,
            "a {label} lifecycle source id must fail validation"
        );
        assert!(
            errors
                .iter()
                .any(|line| line.contains("column 'Source record id'")),
            "the failure must name the source id column: {errors:?}"
        );
    }
}

/// Implements FR-110-AC-4: each participant's decision is authored separately
/// from the overall review decision.
/// Trace: FR-110-AC-4.
#[test]
fn design_review_keeps_different_participant_decisions() {
    let dir = scratch("design-review-participant-decisions");
    let source = skeletons_dir().join("design_review.md");
    let text = fs::read_to_string(source).expect("skeleton");
    let changed = text
        .replacen(
            "| Example participant; replace | Example role; replace | yes | accepted_with_actions | yes |",
            "| Example participant; replace | Example role; replace | yes | rejected | yes |",
            1,
        )
        .replace(
            "| Example participant; replace | Example role; replace | yes | rejected | yes |",
            "| Example participant; replace | Example role; replace | yes | rejected | yes |\n| Another participant; replace | Another role; replace | no | accepted | yes |",
        );
    assert_ne!(changed, text, "design review participant row was not found");
    let copy = dir.join("design_review.md");
    fs::write(&copy, changed).expect("write scratch skeleton");
    let outcome = validate(&copy);
    let _ = fs::remove_dir_all(dir);
    assert!(
        outcome.0,
        "a differing explicit participant decision is valid: {:?}",
        outcome.1
    );
}

/// Implements FR-108-AC-3: every plan cell rejects an unfilled placeholder
/// and names the table field and column in its diagnostic.
#[test]
fn each_risk_management_plan_placeholder_names_its_table_and_column() {
    let cases = [
        (
            "Example only: software hazards and their controls. Replace with the actual plan scope.",
            "<what the plan covers>",
            "'scope': column 'Scope'",
        ),
        (
            "Example only: maintain the risk file",
            "<responsibility>",
            "'responsibilities': column 'Responsibility'",
        ),
        (
            "Example role: risk owner (replace)",
            "<person or role>",
            "'responsibilities': column 'Assigned to'",
        ),
        (
            "Example only: review test evidence",
            "<planned verification method>",
            "'control_verification': column 'Method'",
        ),
        (
            "Example control (replace)",
            "<the controls it verifies>",
            "'control_verification': column 'Applies to'",
        ),
        (
            "Example only: review field incidents",
            "<production or post-production activity>",
            "'production_post_production': column 'Activity'",
        ),
        (
            "Example only: scheduled quality review (replace)",
            "<how it is carried out>",
            "'production_post_production': column 'Method'",
        ),
    ];
    let mut failures = Vec::new();
    for (index, (example, placeholder, expected)) in cases.into_iter().enumerate() {
        let (success, errors) = validate_replaced_cell(
            &format!("plan-cell-{index}"),
            "risk_management_plan",
            example,
            placeholder,
        );
        if success || !errors.iter().any(|line| line.contains(expected)) {
            failures.push(format!("{expected}: {errors:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Implements FR-109-AC-3: every review cell rejects an unfilled placeholder
/// and names the review table and column in its diagnostic.
#[test]
fn each_risk_management_review_placeholder_names_its_table_and_column() {
    let cases = [
        (
            "Example reviewer (replace; no review made)",
            "<person who reviewed>",
            "'review': column 'Reviewer'",
        ),
        (
            " | no | ",
            " | <yes, partly or no> | ",
            "'review': column 'Plan executed'",
        ),
        (
            " | not_ready | ",
            " | <ready or not_ready> | ",
            "'review': column 'Post-production readiness'",
        ),
        (
            "Example only: no review or participant sign-off has taken place.",
            "<the reviewer's statement>",
            "'review': column 'Statement'",
        ),
    ];
    let mut failures = Vec::new();
    for (index, (example, placeholder, expected)) in cases.into_iter().enumerate() {
        let (success, errors) = validate_replaced_cell(
            &format!("review-cell-{index}"),
            "risk_management_review",
            example,
            placeholder,
        );
        if success || !errors.iter().any(|line| line.contains(expected)) {
            failures.push(format!("{expected}: {errors:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
