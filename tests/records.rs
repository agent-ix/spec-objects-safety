//! What Quire extracts from the valid corpus: typed fields resolved in the
//! bundle, availability, the table and `sysml` forms, and the record keys the
//! module reads from tables and frontmatter (assessment, analysis, phase,
//! determination, tension status).

mod support;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::process::Command;
use support::{extract_semantic, fixtures, root};

/// The corpus's own package: a type cell that names a declaration resolves here.
const TYPE_PREFIX: &str = "ix://example-org/example-kb/type/";

const KERNEL_SCALARS: [&str; 11] = [
    "UUID",
    "Boolean",
    "Integer",
    "Float32",
    "Float64",
    "Decimal",
    "String",
    "Timestamp",
    "Duration",
    "Bytes",
    "JsonObject",
];

/// Every safety declaration in the valid corpus.
const DECLARATIONS: [&str; 22] = [
    "spec/HAZ-001.md",
    "spec/HAZ-002.md",
    "spec/FM-001.md",
    "spec/FM-002.md",
    "spec/SIT-001.md",
    "spec/HARM-001.md",
    "spec/EST-001.md",
    "spec/EST-002.md",
    "spec/EST-003.md",
    "spec/POL-001.md",
    "spec/RR-001.md",
    "spec/BR-001.md",
    "spec/ORE-001.md",
    "spec/RMP-001.md",
    "spec/RMR-001.md",
    "spec/TEN-001.md",
    "spec/TEN-002.md",
    "spec/USE-SCENARIO-001.md",
    "spec/USE-ERROR-001.md",
    "spec/USABILITY-EVALUATION-001.md",
    "spec/INDEPENDENCE-POLICY-001.md",
    "spec/RELEASE-ROLES-001.md",
];

fn record(document: &str) -> Value {
    let semantic = extract_semantic(&fixtures().join("valid"), document);
    assert_eq!(semantic["diagnostics"], json!([]), "{document}: {semantic}");
    semantic
}

#[trace("TC-117", "FR-011-AC-1", "FR-011-AC-2")]
#[test]
fn interaction_record_manifest_targets_are_exact() {
    let manifest = std::fs::read_to_string(root().join("spec_objects_safety/manifest.yaml"))
        .expect("manifest");
    let exports = manifest
        .split_once("  exports:\n")
        .expect("exports")
        .1
        .split_once("  # EMPTY ON PURPOSE")
        .expect("end of exports")
        .0;
    for (name, targets) in [
        ("use_scenario", "references: [hazard]"),
        ("use_error", "references: [use_scenario, hazard, control]"),
        (
            "usability_evaluation",
            "references: [use_scenario, use_error, hazard, control]",
        ),
    ] {
        let start = manifest.find(&format!("- name: {name}\n")).expect(name);
        let block = &manifest[start..];
        let end = block[1..]
            .find("\n- name: ")
            .map_or(block.len(), |offset| offset + 1);
        let block = &block[..end];
        let allowed = block
            .split_once("allowed_links:")
            .expect("allowed_links")
            .1
            .split_once("data_schema:")
            .expect("data_schema")
            .0;
        let declared: Vec<_> = allowed
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        assert_eq!(declared, [targets], "{name}: exact allowed targets");
        assert!(
            exports
                .lines()
                .any(|line| line.trim() == format!("- {name}"))
        );
        let schema = match name {
            "use_scenario" => "schemas/UseScenario.json",
            "use_error" => "schemas/UseError.json",
            "usability_evaluation" => "schemas/UsabilityEvaluation.json",
            _ => unreachable!(),
        };
        assert!(block.contains(&format!("schema: {schema}")), "{name}");
    }
    assert!(manifest.contains("id: enterprise\n    version: 1.0.0"));
    assert!(manifest.contains("relationships, located-relationships]"));
}

#[trace("TC-121", "FR-011-AC-6")]
#[test]
fn generated_schemas_match_the_typespec_source() {
    let output = Command::new("node")
        .args(["scripts/generate-schemas.mjs", "--check"])
        .current_dir(root())
        .output()
        .expect("run TypeSpec schema check");
    assert!(
        output.status.success(),
        "schema generation check failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[trace("TC-118", "FR-011-AC-1", "FR-011-AC-3")]
#[test]
fn interaction_record_schemas_require_their_authored_values_and_are_closed() {
    for (name, required, details_name, values) in [
        (
            "UseScenario",
            "scenario",
            "UseScenarioDetails",
            &["user_goal", "intended_actions", "conditions"][..],
        ),
        (
            "UseError",
            "error",
            "UseErrorDetails",
            &["action_or_omission", "consequence"][..],
        ),
        (
            "UsabilityEvaluation",
            "evaluation",
            "UsabilityEvaluationDetails",
            &["method", "evaluated_at", "scope", "result"][..],
        ),
    ] {
        let schema: Value = serde_json::from_slice(
            &std::fs::read(
                root()
                    .join("spec_objects_safety/schemas")
                    .join(format!("{name}.json")),
            )
            .expect("generated schema"),
        )
        .expect("valid generated schema JSON");
        let required_members = schema["required"].as_array().expect("required members");
        assert!(
            required_members.iter().any(|item| item == "fields"),
            "{name}"
        );
        assert!(
            required_members.iter().any(|item| item == required),
            "{name} must require {required}"
        );
        assert_eq!(schema["additionalProperties"], false, "{name}");
        assert!(
            schema["properties"]["relations"]["items"]["$ref"]
                .as_str()
                .is_some_and(|reference| reference.ends_with("/LocatedRelationDecl.json")),
            "{name} must use the located relation carrier"
        );
        assert_eq!(schema["properties"]["fields"]["minItems"], 1, "{name}");
        assert!(
            schema["properties"]["fields"].get("contains").is_some(),
            "{name} must require an identity field"
        );
        let details: Value = serde_json::from_slice(
            &std::fs::read(
                root()
                    .join("spec_objects_safety/schemas")
                    .join(format!("{details_name}.json")),
            )
            .expect("generated details schema"),
        )
        .expect("valid details schema JSON");
        assert_eq!(details["additionalProperties"], false, "{details_name}");
        for value in values {
            assert!(
                details["properties"].get(value).is_some(),
                "{name} has no {required}.{value}"
            );
            assert!(
                details["required"]
                    .as_array()
                    .is_some_and(|members| members.iter().any(|item| item == value)),
                "{name} does not require {required}.{value}"
            );
        }
    }

    let located_relation: Value = serde_json::from_slice(
        &std::fs::read(root().join("spec_objects_safety/schemas/LocatedRelationDecl.json"))
            .expect("located relation schema"),
    )
    .expect("valid located relation schema JSON");
    for member in [
        "name",
        "verb",
        "category",
        "composite",
        "target",
        "multiplicity",
        "sourceMultiplicity",
        "sourceSpan",
    ] {
        assert!(
            located_relation["required"]
                .as_array()
                .is_some_and(|required| required.iter().any(|item| item == member)),
            "located relation schema does not require {member}"
        );
    }
    assert_eq!(located_relation["additionalProperties"], false);
    assert_eq!(
        located_relation["properties"]["sourceMultiplicity"]["$ref"],
        "https://schemas.agent-ix.org/semantic-core/0.4.4/Multiplicity.json"
    );

    let scenario = record("spec/USE-SCENARIO-001.md");
    assert_eq!(
        scenario["record"]["scenario"]["user_goal"],
        "Complete a routine task"
    );
    let error = record("spec/USE-ERROR-001.md");
    assert_eq!(
        error["record"]["error"]["action_or_omission"],
        "Omit the confirmation action"
    );
    let evaluation = record("spec/USABILITY-EVALUATION-001.md");
    assert_eq!(
        evaluation["record"]["evaluation"]["method"],
        "Observed task walkthrough"
    );
    assert_eq!(
        evaluation["record"]["evaluation"]["evaluated_at"],
        "2026-12-21T01:00:00+01:00"
    );

    let relations = |document: &str| {
        record(document)["relations"]
            .as_array()
            .expect("extracted relations")
            .iter()
            .map(|relation| {
                (
                    relation["verb"].as_str().expect("relation verb").to_owned(),
                    relation["target"]
                        .as_str()
                        .expect("relation target")
                        .to_owned(),
                )
            })
            .collect::<Vec<_>>()
    };
    let expected = |ids: &[&str]| {
        ids.iter()
            .map(|id| {
                (
                    "references".to_owned(),
                    format!("ix://example-org/example-kb/{id}"),
                )
            })
            .collect::<BTreeSet<_>>()
    };
    for (document, ids) in [
        ("spec/USE-SCENARIO-001.md", &["HAZ-001"][..]),
        (
            "spec/USE-ERROR-001.md",
            &["USE-SCENARIO-001", "HAZ-001", "CTRL-001"][..],
        ),
        (
            "spec/USABILITY-EVALUATION-001.md",
            &["USE-SCENARIO-001", "USE-ERROR-001"][..],
        ),
    ] {
        let actual: BTreeSet<_> = relations(document).into_iter().collect();
        assert_eq!(actual, expected(ids), "{document}");
    }
}

/// Implements: FR-005-AC-3, FR-005-AC-4, FR-003-AC-4.
#[test]
fn every_declaration_extracts_clean_with_resolved_types() {
    for document in DECLARATIONS {
        let semantic = record(document);
        for field in semantic["fields"].as_array().expect("fields") {
            let target = &field["type"]["target"];
            match target["kind"].as_str() {
                Some("KernelScalar") => assert!(
                    KERNEL_SCALARS.contains(&target["value"].as_str().unwrap_or_default()),
                    "{document}: {target}"
                ),
                Some("SemanticId") => assert!(
                    target["value"]
                        .as_str()
                        .is_some_and(|v| v.starts_with(TYPE_PREFIX)),
                    "{document}: {target}"
                ),
                _ => panic!("{document}: unexpected target {target}"),
            }
        }
        let availability = &semantic["availability"];
        assert_eq!(availability["fields"]["state"], "available", "{document}");
        if document.contains("USE-") || document.contains("USABILITY-") {
            assert_eq!(
                availability["clauses"]["state"], "not_applicable",
                "{document}"
            );
            assert_eq!(
                availability["relations"]["state"], "available",
                "{document}"
            );
        } else {
            assert_eq!(availability["clauses"]["state"], "available", "{document}");
        }
        assert_eq!(
            availability["operations"]["state"], "not_applicable",
            "{document}"
        );
    }
}

/// Implements: FR-005-AC-2, FR-005-CON-2.
#[test]
fn table_and_sysml_forms_extract_identical_fields() {
    for (table, fence) in [
        ("spec/HAZ-001.md", "spec/HAZ-002.md"),
        ("spec/FM-001.md", "spec/FM-002.md"),
    ] {
        let table = record(table);
        let fence = record(fence);
        assert_eq!(table["fieldsForm"], "table");
        assert_eq!(fence["fieldsForm"], "fence");
        assert_eq!(table["fields"], fence["fields"]);
    }
}

/// Implements: FR-004-AC-5, FR-004-AC-6, FR-004-AC-11.
#[test]
fn an_unassessed_axis_is_recorded_as_such_and_never_as_a_scale_value() {
    let assessed = record("spec/HAZ-001.md");
    assert_eq!(assessed["record"]["assessment"]["severity"], "critical");
    assert_eq!(assessed["record"]["assessment"]["likelihood"], "remote");
    let unassessed = record("spec/HAZ-002.md");
    assert_eq!(
        unassessed["record"]["assessment"]["severity"],
        "not_assessed"
    );
    assert_eq!(unassessed["record"]["assessment"]["likelihood"], "unknown");

    assert_eq!(
        record("spec/FM-001.md")["record"]["analysis"]["detection"],
        "direct"
    );
    assert_eq!(
        record("spec/FM-002.md")["record"]["analysis"]["detection"],
        "not_assessed"
    );
}

/// Implements: FR-203-AC-6, FR-204-AC-5.
#[test]
fn phase_is_read_from_frontmatter() {
    for (document, phase) in [
        ("spec/EST-001.md", "pre_control"),
        ("spec/EST-002.md", "post_control"),
        ("spec/EST-003.md", "pre_control"),
    ] {
        assert_eq!(
            record(document)["record"],
            json!({ "phase": phase }),
            "{document}"
        );
    }
}

/// Implements: FR-103-AC-1, FR-103-AC-3, FR-106-AC-1, FR-107-AC-1.
#[test]
fn each_decision_records_who_decided_what_and_why() {
    assert_eq!(
        record("spec/RR-001.md")["record"]["determination"],
        json!({
            "decision": "accepted",
            "rationale": "Within the acceptability policy.",
            "decided_by": "A. Person"
        })
    );
    assert_eq!(
        record("spec/BR-001.md")["record"]["determination"],
        json!({
            "benefit": "Shorter stopping distance in the common case.",
            "decision": "not_accepted",
            "rationale": "The benefit does not outweigh the residual risk.",
            "decided_by": "A. Person"
        })
    );
    assert_eq!(
        record("spec/ORE-001.md")["record"]["determination"],
        json!({
            "product": "Brake controller",
            "decision": "undecided",
            "rationale": "The review of the benefit-risk record is pending."
        })
    );
}

/// Implements: FR-401-AC-2, FR-403-AC-1.
#[test]
fn a_tension_records_its_disposition_and_only_acceptance_names_a_person() {
    let resolved = record("spec/TEN-001.md");
    assert_eq!(resolved["record"]["status"], "resolved-by-design");
    assert!(resolved["record"].get("decided_by").is_none());
    let accepted = record("spec/TEN-002.md");
    assert_eq!(accepted["record"]["status"], "accepted-by-person");
    assert_eq!(accepted["record"]["decided_by"], "A. Person");
}
