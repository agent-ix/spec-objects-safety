//! FR-501 to FR-503: what Quire extracts from the roles of a release and from an
//! independence policy, what the shipped rail policy says about itself, and what
//! `agent-ix-role-independence` reports over the extracted records.

mod support;

use std::fs;
use std::process::Command;
use std::sync::LazyLock;

use agent_ix_role_independence::{
    ApprovalTrail, ErrorCode, FindingCode, IndependencePolicy, ItemReport, Outcome, ReleaseRoles,
    Report, evaluate,
};
use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{copy_tree, extract_semantic, fixtures, root, scratch};

const SHIPPED: &str = "spec_objects_safety/policies/rail-software-independence.md";
const SILS: [&str; 5] = ["SIL 0", "SIL 1", "SIL 2", "SIL 3", "SIL 4"];

/// The record that Quire extracts from a document, without a diagnostic.
fn record(corpus: &std::path::Path, document: &str) -> Value {
    let semantic = extract_semantic(corpus, document);
    assert_eq!(semantic["diagnostics"], json!([]), "{document}: {semantic}");
    semantic["record"].clone()
}

/// The record of a policy text, extracted in a copy of the valid corpus.
fn policy_record(label: &str, text: &str) -> Value {
    let dir = scratch(label);
    copy_tree(&fixtures().join("valid"), &dir);
    fs::write(dir.join("spec/POLICY.md"), text).expect("write policy");
    let record = record(&dir, "spec/POLICY.md");
    let _ = fs::remove_dir_all(dir);
    record
}

fn shipped_text() -> String {
    fs::read_to_string(root().join(SHIPPED)).expect("shipped policy")
}

/// The record of the shipped policy.
static RAIL: LazyLock<Value> = LazyLock::new(|| policy_record("rail-policy", &shipped_text()));

/// A release of one item with everybody that the shipped policy asks for.
fn release(level: &str) -> Value {
    let person = |name: &str, organisation: &str, unit: &str, reports_to: &str| {
        json!({
            "person": name, "identity": format!("{name}@example.org"),
            "organisation": organisation, "unit": unit, "reports_to": reports_to,
        })
    };
    let role = |role: &str, person: &str, approval: &str| json!({"item": "brake", "role": role, "person": person, "approval": approval});
    json!({
        "release": {"product": "Brake controller", "release": "2.4.0"},
        "items": [{"item": "brake", "level": level}],
        "people": [
            person("pat", "Example Rail", "Software", "none"),
            person("rea", "Example Rail", "Software", "pat"),
            person("des", "Example Rail", "Software", "pat"),
            person("tia", "Example Rail", "Test", "pat"),
            person("ver", "Example Rail", "Safety", "hana"),
            person("val", "Example Rail", "Safety", "hana"),
            person("hana", "Example Rail", "Safety", "none"),
            person("ass", "Example Assessors", "Rail", "none"),
        ],
        "roles": [
            role("project_manager", "pat", "none"),
            role("requirements_manager", "rea", "none"),
            role("designer", "des", "none"),
            role("implementer", "des", "none"),
            role("tester", "tia", "none"),
            role("verifier", "ver", "CAR-VER"),
            role("validator", "val", "CAR-VAL"),
            role("assessor", "ass", "CAR-ASS"),
        ],
    })
}

/// An approval trail as Engineering Assurance gives it, cut to one entry.
fn trail(record: &str, status: &str, approver: Option<&str>, complete: bool) -> Value {
    let mut entry = json!({
        "tag": format!("approve/{record}"), "object": "1111", "status": status,
        "claimed_at": "2026-12-01T10:00:00Z", "tag_receipt": "verified",
    });
    if let Some(approver) = approver {
        entry["approver"] = json!(approver);
        entry["meaning"] = json!(["approved"]);
        entry["signature"] = json!({"status": "signed_valid"});
    }
    json!({
        "protocol": "engineering-assurance.approval-trail-result/v1",
        "ea_version": "0.40.0", "generated_at": "2026-12-22T00:00:00Z",
        "record_id": record, "record_digest": format!("sha256:{record}"),
        "trust": {"allowed_signers_sha256": "ab"}, "ordering": "claimed_at_ascending",
        "entries": [entry], "unreadable": [], "complete": complete,
    })
}

fn trails() -> Vec<Value> {
    [("CAR-VER", "ver"), ("CAR-VAL", "val"), ("CAR-ASS", "ass")]
        .map(|(record, person)| {
            let approver = format!("{person}@example.org");
            trail(record, "approved", Some(&approver), true)
        })
        .to_vec()
}

fn run(
    policy: &Value,
    roles: &Value,
    trails: &[Value],
) -> Result<Report, agent_ix_role_independence::Error> {
    let policy: IndependencePolicy = serde_json::from_value(policy.clone()).expect("policy");
    let roles: ReleaseRoles = serde_json::from_value(roles.clone()).expect("roles");
    let trails: Vec<ApprovalTrail> = trails
        .iter()
        .map(|trail| serde_json::from_value(trail.clone()).expect("trail"))
        .collect();
    evaluate(&policy, &roles, &trails)
}

/// The report over the shipped policy with the approvals of [`trails`].
fn rail(roles: &Value) -> Report {
    run(&RAIL, roles, &trails()).expect("a report")
}

fn item<'a>(report: &'a Report, name: &str) -> &'a ItemReport {
    report
        .items
        .iter()
        .find(|item| item.item == name)
        .unwrap_or_else(|| panic!("no item {name}: {report:?}"))
}

/// `(code, roles, people)` of each finding of an item.
fn findings(item: &ItemReport) -> Vec<(FindingCode, Vec<&str>, Vec<&str>)> {
    item.findings
        .iter()
        .map(|finding| {
            assert_eq!(finding.item, item.item);
            assert!(
                finding.message.contains(&item.item) && finding.message.ends_with('.'),
                "{finding:?}"
            );
            (
                finding.code,
                finding.roles.iter().map(String::as_str).collect(),
                finding.people.iter().map(String::as_str).collect(),
            )
        })
        .collect()
}

fn codes(item: &ItemReport) -> Vec<FindingCode> {
    item.findings.iter().map(|finding| finding.code).collect()
}

fn rule(item: &ItemReport, role: &str, separate_from: &str) -> Outcome {
    let found: Vec<_> = item
        .rules
        .iter()
        .filter(|rule| rule.role == role && rule.separate_from == separate_from)
        .collect();
    assert_eq!(found.len(), 1, "{role} from {separate_from}: {found:?}");
    found[0].outcome
}

/// Change the row of a table whose `key` is `name`.
fn set(record: &mut Value, table: &str, key: &str, name: &str, column: &str, value: &str) {
    let row = record[table]
        .as_array_mut()
        .expect("table")
        .iter_mut()
        .find(|row| row[key] == name)
        .unwrap_or_else(|| panic!("no {name} in {table}"));
    row[column] = json!(value);
}

fn give(record: &mut Value, item: &str, role: &str, person: &str) {
    record["roles"]
        .as_array_mut()
        .expect("roles")
        .push(json!({"item": item, "role": role, "person": person, "approval": "none"}));
}

#[trace("FR-501-AC-1", "FR-501-AC-3", "FR-501-AC-4", "FR-502-AC-1")]
#[test]
fn quire_extracts_the_roles_of_a_release_and_the_policy_it_names() {
    let valid = fixtures().join("valid");
    let roles = record(&valid, "spec/RELEASE-ROLES-001.md");
    assert_eq!(
        roles["release"],
        json!({"product": "Brake controller", "release": "2.4.0"})
    );
    assert_eq!(
        roles["items"],
        json!([
            {"item": "brake-logic", "level": "high"},
            {"item": "event-log", "level": "basic"},
        ])
    );
    assert_eq!(
        roles["people"][2],
        json!({"person": "Cem Example", "identity": "cem@example.org",
            "organisation": "Example Rail", "unit": "Verification", "reports_to": "Eva Example"})
    );
    assert_eq!(
        roles["people"][6],
        json!({"person": "Gus Example", "identity": "unknown",
            "organisation": "unknown", "unit": "unknown", "reports_to": "unknown"})
    );
    assert_eq!(roles["roles"].as_array().map(Vec::len), Some(10));
    assert_eq!(
        roles["roles"][2],
        json!({"item": "brake-logic", "role": "verifier", "person": "Cem Example", "approval": "CAR-101"})
    );
    assert_eq!(roles["roles"][9]["person"], "unknown");

    let policy = record(&valid, "spec/INDEPENDENCE-POLICY-001.md");
    assert_eq!(
        policy["levels"],
        json!([{"level": "basic"}, {"level": "high"}])
    );
    assert_eq!(
        policy["required_roles"][2],
        json!({"from_level": "basic", "role": "verifier", "approval": "required"})
    );
    assert_eq!(
        policy["separations"][1],
        json!({"from_level": "high", "role": "validator", "separate_from": "designer",
            "separation": "reporting_line", "sources": "example, other"})
    );

    // The two documents give a report as they are.
    let report = run(&policy, &roles, &[]).expect("a report");
    assert_eq!(report.outcome, Outcome::Missing);
    assert_eq!(
        rule(item(&report, "brake-logic"), "verifier", "designer"),
        Outcome::Met
    );
}

#[trace("FR-501-AC-5")]
#[test]
fn the_record_schemas_hold_no_statement_of_independence_and_no_copy_of_an_approval() {
    for name in [
        "ReleaseRoles",
        "ProductRelease",
        "ReleaseItem",
        "ReleasePerson",
        "RoleHolder",
    ] {
        let path = root().join(format!("spec_objects_safety/schemas/{name}.json"));
        let schema: Value =
            serde_json::from_slice(&fs::read(path).expect(name)).expect("schema JSON");
        assert_eq!(schema["additionalProperties"], false, "{name}");
        for property in schema["properties"].as_object().expect("properties").keys() {
            for refused in ["independ", "approver", "date", "sign", "meaning", "_at"] {
                assert!(!property.contains(refused), "{name} declares {property}");
            }
        }
    }
}

#[trace("FR-502-AC-1", "FR-502-AC-4")]
#[test]
fn the_shipped_policy_says_what_it_is_built_from_and_cites_each_rule() {
    let policy: IndependencePolicy = serde_json::from_value(RAIL.clone()).expect("policy");
    let levels: Vec<_> = policy
        .levels
        .iter()
        .map(|level| level.level.as_str())
        .collect();
    assert_eq!(levels, SILS);
    let statement = &policy.basis.statement;
    assert!(
        statement.contains("free public descriptions"),
        "{statement}"
    );
    assert!(statement.contains("No standard was read"), "{statement}");
    for source in &policy.sources {
        assert!(source.address.starts_with("https://"), "{source:?}");
        assert_eq!(source.read_on.len(), "2026-12-22".len(), "{source:?}");
    }
    assert_eq!(policy.separations.len(), 20);
    for rule in &policy.separations {
        for name in rule.sources.split(',') {
            assert!(
                policy
                    .sources
                    .iter()
                    .any(|source| source.source == name.trim()),
                "{rule:?}"
            );
        }
    }
}

#[trace("FR-502-AC-3")]
#[test]
fn a_changed_row_of_the_policy_changes_the_report() {
    let mut roles = release("SIL 2");
    set(&mut roles, "roles", "role", "verifier", "person", "val");
    set(
        &mut roles, "roles", "role", "verifier", "approval", "CAR-VAL",
    );
    assert_eq!(rail(&roles).outcome, Outcome::Met);

    let text = shipped_text();
    let changed = text.replace(
        "| SIL 3 | verifier | validator |",
        "| SIL 2 | verifier | validator |",
    );
    assert_ne!(changed, text);
    let policy = policy_record("changed-policy", &changed);
    let report = run(&policy, &roles, &trails()).expect("a report");
    assert_eq!(report.outcome, Outcome::NotMet);
    assert_eq!(codes(&report.items[0]), [FindingCode::SamePerson]);
}

#[trace("FR-502-AC-5")]
#[test]
fn the_npm_package_holds_the_shipped_policy() {
    // Packing stages the payload at the package root, so it runs in a copy.
    let dir = scratch("npm-pack");
    for file in ["package.json", "README.md", "LICENSE"] {
        fs::copy(root().join(file), dir.join(file)).expect(file);
    }
    copy_tree(&root().join("scripts"), &dir.join("scripts"));
    copy_tree(
        &root().join("spec_objects_safety"),
        &dir.join("spec_objects_safety"),
    );
    let output = Command::new("npm")
        .args(["pack", "--dry-run", "--json"])
        .current_dir(&dir)
        .output()
        .expect("run npm pack");
    let text = String::from_utf8_lossy(&output.stdout).into_owned()
        + &String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{text}");
    assert!(
        text.contains("policies/rail-software-independence.md"),
        "{text}"
    );
    let _ = fs::remove_dir_all(dir);
}

#[trace("FR-503-AC-1")]
#[test]
fn a_release_that_meets_the_shipped_policy_has_no_finding_at_any_level() {
    for (level, rules) in SILS.into_iter().zip([6, 18, 18, 20, 20]) {
        let report = rail(&release(level));
        let item = item(&report, "brake");
        assert_eq!(item.findings, [], "{level}");
        assert_eq!(report.outcome, Outcome::Met, "{level}");
        assert_eq!(item.rules.len(), rules, "{level}");
        assert!(
            item.rules
                .iter()
                .all(|rule| rule.outcome == Outcome::Met && !rule.sources.is_empty()),
            "{level}: {:?}",
            item.rules
        );
    }
    let report = rail(&release("SIL 4"));
    assert!(report.basis.statement.contains("free public descriptions"));
    assert_eq!(report.sources.len(), 4);
    let last = report.items[0].rules.last().expect("a rule");
    assert_eq!(last.sources, ["csa", "kealu", "heicon"]);
}

#[trace("FR-503-AC-2")]
#[test]
fn an_author_who_verified_the_same_item_is_named_and_another_item_is_not() {
    let mut roles = release("SIL 0");
    roles["items"]
        .as_array_mut()
        .expect("items")
        .push(json!({"item": "log", "level": "SIL 0"}));
    for (role, person) in [
        ("requirements_manager", "rea"),
        ("designer", "tia"),
        ("implementer", "tia"),
        ("tester", "tia"),
        ("verifier", "des"),
        ("validator", "val"),
    ] {
        give(&mut roles, "log", role, person);
    }
    set(&mut roles, "roles", "role", "implementer", "person", "ver");
    let report = rail(&roles);
    let brake = item(&report, "brake");
    assert_eq!(
        findings(brake),
        [(
            FindingCode::SamePerson,
            vec!["verifier", "implementer"],
            vec!["ver"]
        )]
    );
    assert_eq!(brake.outcome, Outcome::NotMet);
    assert_eq!(rule(brake, "verifier", "implementer"), Outcome::NotMet);
    assert_eq!(rule(brake, "verifier", "designer"), Outcome::Met);
    // `des` designed the brake and verified the log: only the approvals are missing there.
    let log = item(&report, "log");
    assert!(!codes(log).contains(&FindingCode::SamePerson), "{log:?}");
    assert_eq!(rule(log, "verifier", "designer"), Outcome::Met);
    assert_eq!(report.outcome, Outcome::NotMet);
}

#[trace("FR-503-AC-3", "FR-503-AC-13")]
#[test]
fn one_identity_under_two_names_is_one_person() {
    let mut roles = release("SIL 0");
    set(
        &mut roles,
        "people",
        "person",
        "ver",
        "identity",
        "  DES@example.org ",
    );
    let report = run(
        &RAIL,
        &roles,
        &[
            trail("CAR-VER", "approved", Some("des@example.org"), true),
            trails()[1].clone(),
            trails()[2].clone(),
        ],
    )
    .expect("a report");
    assert_eq!(
        findings(&report.items[0]),
        [
            (
                FindingCode::PersonContradicted,
                vec!["designer", "implementer", "verifier"],
                vec!["des", "ver"]
            ),
            (
                FindingCode::SamePerson,
                vec!["verifier", "designer"],
                vec!["ver", "des"]
            ),
            (
                FindingCode::SamePerson,
                vec!["verifier", "implementer"],
                vec!["ver", "des"]
            ),
        ]
    );
}

#[trace("FR-503-AC-4")]
#[test]
fn a_validator_below_the_project_manager_is_named_from_the_level_that_forbids_it() {
    for (level, outcome) in SILS.into_iter().zip([
        Outcome::Met,
        Outcome::Met,
        Outcome::Met,
        Outcome::NotMet,
        Outcome::NotMet,
    ]) {
        let mut roles = release(level);
        set(&mut roles, "people", "person", "hana", "reports_to", "pat");
        let report = rail(&roles);
        assert_eq!(report.outcome, outcome, "{level}");
        if outcome == Outcome::NotMet {
            assert_eq!(
                findings(&report.items[0]),
                [(
                    FindingCode::ReportsToOtherRole,
                    vec!["validator", "project_manager"],
                    vec!["val", "pat"]
                )]
            );
        }
    }
    // The rule has one direction.
    let mut roles = release("SIL 4");
    set(&mut roles, "people", "person", "pat", "reports_to", "val");
    assert_eq!(rail(&roles).outcome, Outcome::Met);
}

#[trace("FR-503-AC-5")]
#[test]
fn an_assessor_must_come_from_another_unit() {
    let mut roles = release("SIL 1");
    set(
        &mut roles,
        "people",
        "person",
        "ass",
        "organisation",
        "example  rail",
    );
    set(&mut roles, "people", "person", "ass", "unit", "Assessment");
    assert_eq!(rail(&roles).outcome, Outcome::Met);
    set(&mut roles, "people", "person", "ass", "unit", "software");
    let report = rail(&roles);
    let found = findings(&report.items[0]);
    assert_eq!(found.len(), 4, "{found:?}");
    assert!(
        found.contains(&(
            FindingCode::SameOrganisationalUnit,
            vec!["assessor", "implementer"],
            vec!["ass", "des"]
        )),
        "{found:?}"
    );
    // A unit of the same name in another organisation is another unit.
    set(
        &mut roles,
        "people",
        "person",
        "ass",
        "organisation",
        "Example Assessors",
    );
    assert_eq!(rail(&roles).outcome, Outcome::Met);
}

#[trace("FR-503-AC-6")]
#[test]
fn a_missing_role_and_an_unknown_person_are_missing_and_never_met() {
    let mut roles = release("SIL 1");
    roles["roles"]
        .as_array_mut()
        .expect("roles")
        .retain(|row| row["role"] != "assessor");
    let report = rail(&roles);
    let brake = item(&report, "brake");
    assert_eq!(
        findings(brake),
        [(FindingCode::RoleMissing, vec!["assessor"], vec![])]
    );
    assert_eq!(rule(brake, "assessor", "designer"), Outcome::Missing);
    assert_eq!(report.outcome, Outcome::Missing);

    for person in ["unknown", "Nobody Listed"] {
        let mut roles = release("SIL 1");
        set(&mut roles, "roles", "role", "verifier", "person", person);
        let report = rail(&roles);
        let brake = item(&report, "brake");
        assert_eq!(
            findings(brake),
            [(FindingCode::PersonUnknown, vec!["verifier"], vec![person])]
        );
        for other in ["designer", "implementer", "requirements_manager", "tester"] {
            assert_eq!(rule(brake, "verifier", other), Outcome::Missing);
        }
        assert_eq!(rule(brake, "assessor", "verifier"), Outcome::Missing);
        assert_eq!(report.outcome, Outcome::Missing);
    }

    // The same unlisted name in both roles is still one person.
    let mut roles = release("SIL 0");
    set(
        &mut roles,
        "roles",
        "role",
        "verifier",
        "person",
        "Nobody Listed",
    );
    set(
        &mut roles,
        "roles",
        "role",
        "designer",
        "person",
        "nobody listed",
    );
    let report = rail(&roles);
    assert_eq!(
        rule(&report.items[0], "verifier", "designer"),
        Outcome::NotMet
    );
    // `unknown` in both is not, and a row for it in the People table changes nothing.
    list_again(&mut roles, "pat", "identity", "someone@example.org");
    set(
        &mut roles,
        "people",
        "person",
        "pat again",
        "person",
        "Unknown",
    );
    set(&mut roles, "roles", "role", "verifier", "person", "unknown");
    set(&mut roles, "roles", "role", "designer", "person", "unknown");
    let report = rail(&roles);
    assert!(codes(&report.items[0]).contains(&FindingCode::PersonUnknown));
    assert_eq!(
        rule(&report.items[0], "verifier", "designer"),
        Outcome::Missing
    );
}

#[trace("FR-503-AC-7")]
#[test]
fn an_unknown_fact_about_a_person_is_missing() {
    for (person, column, value, code) in [
        ("tia", "identity", "unknown", FindingCode::IdentityUnknown),
        (
            "ass",
            "organisation",
            "unknown",
            FindingCode::OrganisationUnknown,
        ),
        (
            "val",
            "reports_to",
            "unknown",
            FindingCode::ReportingLineUnknown,
        ),
        (
            "hana",
            "reports_to",
            "Somebody Else",
            FindingCode::ReportingLineUnknown,
        ),
        (
            "hana",
            "reports_to",
            "val",
            FindingCode::ReportingLineUnknown,
        ),
    ] {
        let mut roles = release("SIL 4");
        set(&mut roles, "people", "person", person, column, value);
        let report = rail(&roles);
        let brake = item(&report, "brake");
        assert_eq!(codes(brake), [code], "{person} {column}: {brake:?}");
        assert_eq!(report.outcome, Outcome::Missing, "{person} {column}");
        assert!(
            brake
                .rules
                .iter()
                .any(|rule| rule.outcome == Outcome::Missing),
            "{person} {column}"
        );
    }
    // The unit matters only inside one organisation.
    let mut roles = release("SIL 4");
    set(&mut roles, "people", "person", "ass", "unit", "unknown");
    assert_eq!(rail(&roles).outcome, Outcome::Met);
    set(
        &mut roles,
        "people",
        "person",
        "ass",
        "organisation",
        "Example Rail",
    );
    assert_eq!(
        codes(&rail(&roles).items[0]),
        [FindingCode::OrganisationUnknown]
    );
}

#[trace("FR-503-AC-8")]
#[test]
fn a_level_that_the_policy_does_not_list_is_missing() {
    let report = rail(&release("SIL 5"));
    assert_eq!(
        findings(&report.items[0]),
        [(FindingCode::LevelWithoutRules, vec![], vec![])]
    );
    assert_eq!(report.outcome, Outcome::Missing);
    assert_eq!(report.items[0].holders.len(), 8);
}

#[trace("FR-503-AC-9")]
#[test]
fn an_approval_counts_only_when_the_holder_signed_it() {
    let roles = release("SIL 0");
    let report = rail(&roles);
    let verifier = report.items[0]
        .holders
        .iter()
        .find(|holder| holder.role == "verifier")
        .expect("verifier");
    assert_eq!(
        serde_json::to_value(verifier).expect("JSON"),
        json!({
            "role": "verifier", "person": "ver", "organisation": "Example Rail", "unit": "Safety",
            "approval": {
                "record_id": "CAR-VER", "record_digest": "sha256:CAR-VER",
                "signed": [{"tag": "approve/CAR-VER", "claimed_at": "2026-12-01T10:00:00Z", "meaning": ["approved"]}],
            },
        })
    );

    let with = |first: Vec<Value>| {
        let mut all = first;
        all.extend(trails().into_iter().skip(1));
        let report = run(&RAIL, &roles, &all).expect("a report");
        assert_eq!(report.outcome, Outcome::Missing);
        assert!(
            report.items[0]
                .findings
                .iter()
                .all(|finding| finding.roles == ["verifier"] && finding.people == ["ver"])
        );
        codes(&report.items[0])
    };
    assert_eq!(with(vec![]), [FindingCode::ApprovalTrailMissing]);
    let own = Some("ver@example.org");
    assert_eq!(
        with(vec![trail("CAR-VER", "approved", own, false)]),
        [FindingCode::ApprovalTrailIncomplete]
    );
    for (status, approver) in [
        ("approved", Some("des@example.org")),
        ("accepted", None),
        ("untrusted_signer", own),
    ] {
        assert_eq!(
            with(vec![trail("CAR-VER", status, approver, true)]),
            [FindingCode::ApprovalNotVerified],
            "{status}"
        );
    }

    let mut none = roles.clone();
    set(&mut none, "roles", "role", "verifier", "approval", "none");
    assert_eq!(codes(&rail(&none).items[0]), [FindingCode::ApprovalMissing]);
    // The policy asks for no approval by the designer, and a named one is checked.
    let mut designer = roles.clone();
    set(
        &mut designer,
        "roles",
        "role",
        "designer",
        "approval",
        "CAR-DES",
    );
    assert_eq!(
        codes(&rail(&designer).items[0]),
        [FindingCode::ApprovalTrailMissing]
    );
    // An unknown identity matches no approver, not even one of that name.
    let mut unknown = roles.clone();
    set(
        &mut unknown,
        "people",
        "person",
        "ver",
        "identity",
        "unknown",
    );
    let mut all = trails();
    all[0] = trail("CAR-VER", "approved", Some("unknown"), true);
    let report = run(&RAIL, &unknown, &all).expect("a report");
    assert_eq!(codes(&report.items[0]), [FindingCode::IdentityUnknown]);
}

#[trace("FR-503-AC-9")]
#[test]
fn a_trail_that_engineering_assurance_wrote_is_read_as_it_is() {
    // Written by `engineering-assurance approval-trail` 0.20.0 for a tag signed with a
    // throwaway key. The request had no receipt context, so the trail is not complete.
    let path = fixtures().join("approval-trail/CAR-101.json");
    let mut trail: Value =
        serde_json::from_slice(&fs::read(path).expect("trail")).expect("trail JSON");
    let valid = fixtures().join("valid");
    let policy = record(&valid, "spec/INDEPENDENCE-POLICY-001.md");
    let roles = record(&valid, "spec/RELEASE-ROLES-001.md");
    let about_verifier = |trail: &Value| {
        let report = run(&policy, &roles, std::slice::from_ref(trail)).expect("a report");
        let brake = item(&report, "brake-logic");
        let holder = brake
            .holders
            .iter()
            .find(|holder| holder.role == "verifier")
            .expect("verifier");
        let approval = holder.approval.as_ref().expect("approval");
        assert_eq!(approval.signed.len(), 1);
        assert_eq!(approval.signed[0].meaning, ["verification is complete"]);
        brake
            .findings
            .iter()
            .filter(|finding| finding.roles == ["verifier"])
            .map(|finding| finding.code)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        about_verifier(&trail),
        [FindingCode::ApprovalTrailIncomplete]
    );
    trail["complete"] = json!(true);
    assert_eq!(about_verifier(&trail), []);
}

#[trace("FR-503-AC-10")]
#[test]
fn contradicting_inputs_give_an_error_that_names_the_value() {
    type Change = fn(&mut Value, &mut Value, &mut Vec<Value>);
    fn again(record: &mut Value, table: &str) {
        let rows = record[table].as_array_mut().expect("table");
        rows.push(rows[0].clone());
    }
    let cases: [(ErrorCode, &str, Change); 16] = [
        (ErrorCode::ListedTwice, "SIL 0", |policy, _, _| {
            again(policy, "levels");
        }),
        (ErrorCode::ListedTwice, "csa", |policy, _, _| {
            again(policy, "sources");
        }),
        (
            ErrorCode::ListedTwice,
            "requirements_manager",
            |policy, _, _| again(policy, "required_roles"),
        ),
        (ErrorCode::ListedTwice, "brake", |_, roles, _| {
            again(roles, "items");
        }),
        (ErrorCode::ListedTwice, "pat", |_, roles, _| {
            again(roles, "people");
        }),
        (ErrorCode::ListedTwice, "project_manager", |_, roles, _| {
            again(roles, "roles");
        }),
        (ErrorCode::UnlistedLevel, "SIL 9", |policy, _, _| {
            policy["separations"][0]["from_level"] = json!("SIL 9");
        }),
        (ErrorCode::UnlistedLevel, "SIL 8", |policy, _, _| {
            policy["required_roles"][0]["from_level"] = json!("SIL 8");
        }),
        (ErrorCode::UnlistedSource, "rumour", |policy, _, _| {
            policy["separations"][0]["sources"] = json!("csa, rumour");
        }),
        (ErrorCode::SameRole, "designer", |policy, _, _| {
            policy["separations"][0]["role"] = json!("designer");
            policy["separations"][0]["separate_from"] = json!("designer");
        }),
        (ErrorCode::ListedTwice, "approved", |policy, _, _| {
            again(policy, "approval_meanings");
        }),
        (ErrorCode::Empty, "approval meaning", |policy, _, _| {
            policy["approval_meanings"] = json!([]);
        }),
        (ErrorCode::Empty, "level", |policy, _, _| {
            policy["levels"] = json!([]);
        }),
        (ErrorCode::UnlistedItem, "door", |_, roles, _| {
            roles["roles"][0]["item"] = json!("door");
        }),
        (ErrorCode::TrailProtocol, "other/v1", |_, _, trails| {
            trails[0]["protocol"] = json!("other/v1");
        }),
        (ErrorCode::RepeatedTrail, "CAR-VER", |_, _, trails| {
            trails.push(trails[0].clone());
        }),
    ];
    for (code, value, change) in cases {
        let (mut policy, mut roles, mut trails) = (RAIL.clone(), release("SIL 1"), trails());
        change(&mut policy, &mut roles, &mut trails);
        let error = run(&policy, &roles, &trails).expect_err(value);
        assert_eq!(error.code(), code, "{error}");
        assert!(error.to_string().contains(value), "{error}");
    }
    let mut roles = release("SIL 1");
    roles["items"] = json!([]);
    roles["roles"] = json!([]);
    let error = run(&RAIL, &roles, &[]).expect_err("no item");
    assert_eq!(error.code(), ErrorCode::Empty);
}

#[trace("FR-503-AC-11")]
#[test]
fn the_report_is_repeatable_and_never_states_independence() {
    let mut roles = release("SIL 4");
    set(&mut roles, "roles", "role", "validator", "person", "des");
    let text = |report: &Report| serde_json::to_string(report).expect("JSON");
    let report = rail(&roles);
    assert_eq!(text(&report), text(&rail(&roles)));
    fn members(value: &Value, found: &mut Vec<String>) {
        match value {
            Value::Object(object) => {
                for (name, value) in object {
                    found.push(name.clone());
                    members(value, found);
                }
            }
            Value::Array(values) => values.iter().for_each(|value| members(value, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    members(&serde_json::to_value(&report).expect("JSON"), &mut found);
    assert!(!found.is_empty());
    assert!(found.iter().all(|name| !name.contains("independ")));
}

#[trace("FR-503-AC-12")]
#[test]
fn each_holder_of_a_role_is_checked() {
    let mut roles = release("SIL 0");
    give(&mut roles, "brake", "implementer", "ver");
    let report = rail(&roles);
    assert_eq!(
        findings(&report.items[0]),
        [(
            FindingCode::SamePerson,
            vec!["verifier", "implementer"],
            vec!["ver"]
        )]
    );
    // A second verifier without an approval does not hide behind the first.
    let mut roles = release("SIL 0");
    give(&mut roles, "brake", "verifier", "hana");
    assert_eq!(
        findings(&rail(&roles).items[0]),
        [(FindingCode::ApprovalMissing, vec!["verifier"], vec!["hana"])]
    );
    // A second verifier who wrote the code is named although the first did not.
    let mut roles = release("SIL 0");
    give(&mut roles, "brake", "verifier", "des");
    assert_eq!(
        findings(&rail(&roles).items[0]),
        [
            (FindingCode::ApprovalMissing, vec!["verifier"], vec!["des"]),
            (
                FindingCode::SamePerson,
                vec!["verifier", "designer"],
                vec!["des"]
            ),
            (
                FindingCode::SamePerson,
                vec!["verifier", "implementer"],
                vec!["des"]
            ),
        ]
    );
}

/// The trail of the verifier with one entry per `(claimed time, meanings)`.
fn signed_by_verifier(entries: &[(Option<&str>, &[&str])]) -> Vec<Value> {
    let mut all = trails();
    all[0]["entries"] = entries
        .iter()
        .enumerate()
        .map(|(index, (claimed_at, meaning))| {
            json!({"tag": format!("approve/{index}"), "status": "approved",
                "approver": "ver@example.org", "claimed_at": claimed_at, "meaning": meaning})
        })
        .collect();
    all
}

#[trace("FR-503-AC-9")]
#[test]
fn an_approval_stands_only_while_the_latest_entry_states_one() {
    let (first, second) = (Some("2026-12-01T10:00:00Z"), Some("2026-12-02T10:00:00Z"));
    let roles = release("SIL 4");
    let checked = |entries: &[(Option<&str>, &[&str])]| {
        let report = run(&RAIL, &roles, &signed_by_verifier(entries)).expect("a report");
        let brake = &report.items[0];
        let verifier = brake.holders.iter().find(|it| it.role == "verifier");
        let approval = verifier.and_then(|it| it.approval.as_ref());
        assert_eq!(approval.expect("approval").signed.len(), entries.len());
        assert_eq!(report.outcome == Outcome::Met, brake.findings.is_empty());
        findings(brake)
            .into_iter()
            .map(|(code, roles, people)| {
                assert_eq!((roles, people), (vec!["verifier"], vec!["ver"]));
                code
            })
            .collect::<Vec<_>>()
    };
    let not_standing = [FindingCode::ApprovalNotStanding];
    let approved: &[&str] = &["approved"];
    let revoked: &[&str] = &["revoked"];
    for refused in [
        // Withdrawn, in either order of the document.
        &[(first, approved), (second, revoked)][..],
        &[(second, revoked), (first, approved)],
        // Refused, half stated and not stated.
        &[(first, &["rejected: tests fail"])],
        &[(first, &["approved", "revoked"])],
        &[(first, &[])],
        // Nobody can tell which came last.
        &[(first, approved), (first, revoked)],
        &[(first, approved), (None, revoked)],
        &[(first, revoked), (None, approved)],
    ] {
        assert_eq!(checked(refused), not_standing, "{refused:?}");
    }
    for standing in [
        &[(first, approved)][..],
        &[(None, approved)],
        &[(first, &["  Approved "])],
        &[(first, revoked), (second, approved)],
    ] {
        assert_eq!(checked(standing), [], "{standing:?}");
    }

    // The meanings are data of the policy.
    let mut policy = RAIL.clone();
    policy["approval_meanings"] = json!([{"meaning": "verification is complete"}]);
    let trails = signed_by_verifier(&[(first, &["Verification is complete"])]);
    let report = run(&policy, &roles, &trails).expect("a report");
    let not_standing: Vec<_> = findings(&report.items[0])
        .into_iter()
        .map(|(code, roles, _)| (code, roles))
        .collect();
    assert_eq!(
        not_standing,
        [
            (FindingCode::ApprovalNotStanding, vec!["validator"]),
            (FindingCode::ApprovalNotStanding, vec!["assessor"]),
        ]
    );
}

/// A second row for the identity of `person`, with one changed column.
fn list_again(record: &mut Value, person: &str, column: &str, value: &str) {
    let people = record["people"].as_array_mut().expect("people");
    let mut row = people
        .iter()
        .find(|row| row["person"] == person)
        .expect(person)
        .clone();
    row["person"] = json!(format!("{person} again"));
    row[column] = json!(value);
    people.push(row);
}

#[trace("FR-503-AC-13")]
#[test]
fn rows_of_one_identity_that_differ_are_never_judged_by_one_of_them() {
    for (person, column, value, role, other) in [
        (
            "ass",
            "organisation",
            "Example Rail",
            "assessor",
            "designer",
        ),
        ("ass", "unit", "Software", "assessor", "designer"),
        ("ass", "organisation", "unknown", "assessor", "designer"),
        ("val", "reports_to", "pat", "validator", "project_manager"),
        (
            "val",
            "reports_to",
            "unknown",
            "validator",
            "project_manager",
        ),
        // The manager of the validator holds no role.
        ("hana", "reports_to", "pat", "validator", "project_manager"),
    ] {
        let mut roles = release("SIL 4");
        list_again(&mut roles, person, column, value);
        let report = rail(&roles);
        let brake = &report.items[0];
        let again = format!("{person} again");
        let of_roles: Vec<&str> = if person == "hana" { vec![] } else { vec![role] };
        assert_eq!(
            findings(brake),
            [(
                FindingCode::PersonContradicted,
                of_roles,
                vec![person, &again]
            )],
            "{person} {column} {value}"
        );
        assert_eq!(
            rule(brake, role, other),
            Outcome::Missing,
            "{person} {column}"
        );
        assert_eq!(report.outcome, Outcome::Missing);
    }
    // An identity that differs only in spelling is no way around it.
    let mut roles = release("SIL 4");
    list_again(&mut roles, "val", "reports_to", "pat");
    set(
        &mut roles,
        "people",
        "person",
        "val again",
        "identity",
        "val@example.org.",
    );
    assert_eq!(
        codes(&rail(&roles).items[0]),
        [FindingCode::PersonContradicted]
    );
    // Rows that agree are one person under two names.
    let mut roles = release("SIL 4");
    list_again(&mut roles, "val", "unit", "safety");
    list_again(&mut roles, "hana", "unit", "Safety");
    set(
        &mut roles,
        "people",
        "person",
        "val again",
        "reports_to",
        "hana again",
    );
    assert_eq!(rail(&roles).outcome, Outcome::Met);
}

#[trace("FR-503-AC-14")]
#[test]
fn a_role_that_the_policy_does_not_name_is_not_passed_over() {
    for name in ["implementor", "Project-Manager"] {
        let mut roles = release("SIL 4");
        give(&mut roles, "brake", name, "ver");
        let report = rail(&roles);
        assert_eq!(
            findings(&report.items[0]),
            [(FindingCode::RoleWithoutRules, vec![name], vec!["ver"])]
        );
        assert_eq!(report.outcome, Outcome::Missing);
    }
    // The table names the assessor and the project manager only from SIL 1.
    assert_eq!(rail(&release("SIL 0")).outcome, Outcome::Met);
}

#[trace("FR-503-AC-15")]
#[test]
fn a_difference_in_spelling_never_separates_two_people() {
    let assessed_by = |own: &str, organisation: &str, unit: &str| {
        let mut roles = release("SIL 4");
        for person in ["pat", "rea", "des", "tia", "ver", "val", "hana"] {
            set(&mut roles, "people", "person", person, "organisation", own);
        }
        set(
            &mut roles,
            "people",
            "person",
            "ass",
            "organisation",
            organisation,
        );
        set(&mut roles, "people", "person", "ass", "unit", unit);
        rail(&roles)
    };
    for (own, organisation) in [
        ("Bahn Zu\u{308}rich", "Bahn Z\u{fc}rich"),
        ("Example Rail", "Example\u{200b} Rail"),
        ("Example Rail", "Example\u{a0}Rail"),
        ("Example Rail", "\u{feff}EXAMPLE RAIL\u{2060}"),
    ] {
        let report = assessed_by(own, organisation, "Software");
        assert_eq!(
            rule(&report.items[0], "assessor", "designer"),
            Outcome::NotMet,
            "{organisation:?}"
        );
    }
    for (own, organisation, unit) in [
        ("Example Rail", "Example-Rail", "Software"),
        ("Example Rail", "Example Rail.", "Software"),
        ("Example Rail", "ExampleRail", "Software"),
        ("Example Rail", "Example\u{200b}Rail", "Software"),
        ("Bahn Z\u{fc}rich", "Bahn Zurich", "Software"),
        ("Example Rail", "Example Rail", "Soft-ware"),
        ("Example Rail", "Example-Rail", "Soft-ware"),
    ] {
        let report = assessed_by(own, organisation, unit);
        let brake = &report.items[0];
        assert_eq!(rule(brake, "assessor", "designer"), Outcome::Missing);
        assert_eq!(
            report.outcome,
            Outcome::Missing,
            "{organisation:?} {unit:?}"
        );
        assert!(
            findings(brake).contains(&(
                FindingCode::SpellingUnclear,
                vec!["assessor", "designer"],
                vec!["ass", "des"]
            )),
            "{brake:?}"
        );
    }
    // Another unit separates them whatever the organisation is called.
    assert_eq!(
        assessed_by("Example Rail", "Example-Rail", "Assessment").outcome,
        Outcome::Met
    );

    let mut roles = release("SIL 0");
    set(
        &mut roles,
        "people",
        "person",
        "ver",
        "identity",
        "des@example-org.",
    );
    let report = rail(&roles);
    let brake = &report.items[0];
    assert_eq!(rule(brake, "verifier", "designer"), Outcome::Missing);
    assert!(
        codes(brake).contains(&FindingCode::SpellingUnclear),
        "{brake:?}"
    );
}

#[trace("FR-503-AC-16")]
#[test]
fn a_cell_that_states_no_fact_is_not_known() {
    for value in ["none", "None", "n/a", "-", "?", "TBD", "not known"] {
        for (person, column, code) in [
            ("tia", "identity", FindingCode::IdentityUnknown),
            ("ass", "organisation", FindingCode::OrganisationUnknown),
        ] {
            let mut roles = release("SIL 4");
            set(&mut roles, "people", "person", person, column, value);
            let report = rail(&roles);
            assert_eq!(codes(&report.items[0]), [code], "{column} {value}");
            assert_eq!(report.outcome, Outcome::Missing);
        }
        let mut roles = release("SIL 4");
        set(
            &mut roles,
            "people",
            "person",
            "ass",
            "organisation",
            "Example Rail",
        );
        set(&mut roles, "people", "person", "ass", "unit", value);
        assert_eq!(
            codes(&rail(&roles).items[0]),
            [FindingCode::OrganisationUnknown],
            "unit {value}"
        );
    }
}

#[trace("FR-503-AC-13", "FR-503-AC-15")]
#[test]
fn people_whose_names_are_alike_are_not_told_apart() {
    for name in [
        "Ada-Example",
        "Ada Example.",
        "AdaExample",
        "Ad\u{e1} Example",
    ] {
        let mut roles = release("SIL 4");
        set(
            &mut roles,
            "people",
            "person",
            "des",
            "person",
            "Ada Example",
        );
        for role in ["designer", "implementer"] {
            set(&mut roles, "roles", "role", role, "person", "Ada Example");
        }
        // The same facts under another identity, so that only the names are in question.
        list_again(&mut roles, "Ada Example", "identity", "ver@example.org");
        set(
            &mut roles,
            "people",
            "person",
            "Ada Example again",
            "person",
            name,
        );
        set(&mut roles, "roles", "role", "verifier", "person", name);
        roles["people"]
            .as_array_mut()
            .expect("people")
            .retain(|row| row["person"] != "ver");
        let report = rail(&roles);
        let brake = &report.items[0];
        assert_eq!(
            findings(brake),
            [
                (
                    FindingCode::SpellingUnclear,
                    vec!["verifier", "designer"],
                    vec![name, "Ada Example"]
                ),
                (
                    FindingCode::SpellingUnclear,
                    vec!["verifier", "implementer"],
                    vec![name, "Ada Example"]
                ),
            ],
            "{name}"
        );
        assert_eq!(rule(brake, "verifier", "designer"), Outcome::Missing);
        assert_eq!(report.outcome, Outcome::Missing);
    }

    // Rows with names that are alike must agree, for a holder and for a manager.
    for (person, name, column, value, role, other) in [
        (
            "hana",
            "Hana.",
            "reports_to",
            "pat",
            "validator",
            "project_manager",
        ),
        (
            "val",
            "V-al",
            "reports_to",
            "pat",
            "validator",
            "project_manager",
        ),
        (
            "ass",
            "\"Ass\"",
            "organisation",
            "Example Rail",
            "assessor",
            "designer",
        ),
    ] {
        let mut roles = release("SIL 4");
        list_again(&mut roles, person, column, value);
        let again = format!("{person} again");
        set(
            &mut roles,
            "people",
            "person",
            &again,
            "identity",
            "x1@example.org",
        );
        set(&mut roles, "people", "person", &again, "person", name);
        let report = rail(&roles);
        let brake = &report.items[0];
        assert_eq!(codes(brake), [FindingCode::PersonContradicted], "{name}");
        assert_eq!(brake.findings[0].people, [person, name]);
        assert_eq!(rule(brake, role, other), Outcome::Missing, "{name}");
    }

    // `ver` is alike to a row that has the identity of the designer.
    let mut roles = release("SIL 0");
    list_again(&mut roles, "des", "unit", "Software");
    set(
        &mut roles,
        "people",
        "person",
        "des again",
        "person",
        "Ver.",
    );
    set(&mut roles, "people", "person", "ver", "unit", "Software");
    set(&mut roles, "people", "person", "ver", "reports_to", "pat");
    let report = rail(&roles);
    assert_eq!(
        codes(&report.items[0]),
        [FindingCode::SpellingUnclear, FindingCode::SpellingUnclear]
    );
    assert_eq!(
        rule(&report.items[0], "verifier", "designer"),
        Outcome::Missing
    );

    // Letters tell two people apart.
    let mut roles = release("SIL 4");
    list_again(&mut roles, "ver", "identity", "x1@example.org");
    set(
        &mut roles,
        "people",
        "person",
        "ver again",
        "person",
        "Ver (Test)",
    );
    set(&mut roles, "people", "person", "Ver (Test)", "unit", "Test");
    assert_eq!(rail(&roles).outcome, Outcome::Met);
}

#[trace("FR-503-AC-9")]
#[test]
fn a_withdrawal_under_a_near_spelling_of_the_holder_is_not_ignored() {
    let with = |entries: &[(&str, &str, &str)]| {
        let mut all = trails();
        all[0]["entries"] = entries
            .iter()
            .map(|(approver, claimed_at, meaning)| {
                json!({"tag": "approve/x", "status": "approved", "approver": approver,
                    "claimed_at": claimed_at, "meaning": [meaning]})
            })
            .collect();
        let report = run(&RAIL, &release("SIL 4"), &all).expect("a report");
        assert_eq!(
            report.outcome == Outcome::Met,
            codes(&report.items[0]).is_empty()
        );
        codes(&report.items[0])
    };
    let (first, second) = ("2026-12-01T10:00:00Z", "2026-12-02T10:00:00Z");
    let (own, near) = ("ver@example.org", "ver@example-org");
    let spelling = [FindingCode::SpellingUnclear];
    assert_eq!(
        with(&[(own, first, "approved"), (near, second, "revoked")]),
        spelling
    );
    assert_eq!(
        with(&[(own, first, "approved"), (near, first, "revoked")]),
        spelling
    );
    // The later approval of the holder settles it.
    assert_eq!(
        with(&[(near, first, "revoked"), (own, second, "approved")]),
        []
    );
    // The near spelling never approves for the holder.
    assert_eq!(
        with(&[(near, first, "approved")]),
        [FindingCode::ApprovalNotVerified]
    );
    assert_eq!(
        with(&[(own, first, "revoked"), (near, second, "approved")]),
        [FindingCode::ApprovalNotStanding]
    );
    // Somebody else is somebody else.
    let other = "tia@example.org";
    assert_eq!(
        with(&[(own, first, "approved"), (other, second, "revoked")]),
        []
    );
}

#[trace("FR-503-AC-9")]
#[test]
fn a_withdrawal_by_the_identity_of_a_linked_row_is_not_ignored() {
    let own = "ver@example.org";
    let (first, second) = ("2026-12-01T10:00:00Z", "2026-12-02T10:00:00Z");
    // The other row is linked by its name, or through a third row.
    for names in [
        &["Ver."][..],
        &["V-er"][..],
        &["ver again", "Ver Again."][..],
    ] {
        let mut roles = release("SIL 4");
        list_again(&mut roles, "ver", "identity", "v2@rail.example");
        set(
            &mut roles,
            "people",
            "person",
            "ver again",
            "person",
            names[0],
        );
        if let Some(third) = names.get(1) {
            // `ver again` has the identity of the holder, and the third row has its name.
            set(&mut roles, "people", "person", names[0], "identity", own);
            list_again(&mut roles, "ver", "identity", "v2@rail.example");
            set(&mut roles, "people", "person", "ver again", "person", third);
        }
        let with = |entries: &[(&str, &str, &str)]| {
            let mut all = trails();
            all[0]["entries"] = entries
                .iter()
                .map(|(approver, claimed_at, meaning)| {
                    json!({"tag": "approve/x", "status": "approved", "approver": approver,
                        "claimed_at": claimed_at, "meaning": [meaning]})
                })
                .collect();
            let report = run(&RAIL, &roles, &all).expect("a report");
            codes(&report.items[0])
        };
        for other in ["v2@rail.example", "v2@rail-example"] {
            assert_eq!(
                with(&[(own, first, "approved"), (other, second, "revoked")]),
                [FindingCode::SpellingUnclear],
                "{names:?} {other}"
            );
            // The later approval of the holder settles it.
            assert_eq!(
                with(&[(other, first, "revoked"), (own, second, "approved")]),
                [],
                "{names:?} {other}"
            );
            // The other identity never approves for the holder.
            assert_eq!(
                with(&[(other, first, "approved")]),
                [FindingCode::ApprovalNotVerified],
                "{names:?} {other}"
            );
        }
    }
}

#[trace("FR-503-AC-15")]
#[test]
fn a_vowel_sign_is_a_letter_and_an_accent_is_not() {
    // Devanagari and Thai write vowels as combining marks.
    for (one, other) in [
        ("\u{938}\u{940}\u{92e}\u{93e}", "\u{938}\u{94b}\u{92e}"),
        ("\u{930}\u{93e}\u{92e}", "\u{930}\u{92e}\u{93e}"),
        ("\u{e01}\u{e34}\u{e19}", "\u{e01}\u{e38}\u{e19}"),
    ] {
        let mut roles = release("SIL 4");
        for (person, name, roles_held) in [
            ("des", one, &["designer", "implementer"][..]),
            ("ver", other, &["verifier"][..]),
        ] {
            set(&mut roles, "people", "person", person, "person", name);
            for role in roles_held {
                set(&mut roles, "roles", "role", role, "person", name);
            }
        }
        let report = rail(&roles);
        assert_eq!(findings(&report.items[0]), [], "{one} {other}");
        assert_eq!(report.outcome, Outcome::Met, "{one} {other}");

        // The same pair as two units of one organisation.
        let mut roles = release("SIL 4");
        set(
            &mut roles,
            "people",
            "person",
            "ass",
            "organisation",
            "Example Rail",
        );
        set(&mut roles, "people", "person", "ass", "unit", one);
        set(&mut roles, "people", "person", "des", "unit", other);
        assert_eq!(rail(&roles).outcome, Outcome::Met, "{one} {other}");
    }

    for (one, other) in [("Rene\u{301}", "Rene"), ("Zu\u{308}rich", "Zurich")] {
        let mut roles = release("SIL 4");
        set(
            &mut roles,
            "people",
            "person",
            "ass",
            "organisation",
            "Example Rail",
        );
        set(&mut roles, "people", "person", "ass", "unit", one);
        set(&mut roles, "people", "person", "des", "unit", other);
        let report = rail(&roles);
        assert_eq!(
            codes(&report.items[0]),
            // One from the designer and one from the implementer, who is the same person.
            [FindingCode::SpellingUnclear, FindingCode::SpellingUnclear],
            "{one} {other}"
        );
    }
}

#[trace("FR-503-AC-15")]
#[test]
fn a_mark_that_writers_leave_out_or_swap_does_not_tell_two_values_apart() {
    let twice = [FindingCode::SpellingUnclear, FindingCode::SpellingUnclear];
    for (one, other) in [
        // Arabic with and without the hamza, and with and without the shadda.
        (
            "\u{623}\u{62d}\u{645}\u{62f}",
            "\u{627}\u{62d}\u{645}\u{62f}",
        ),
        (
            "\u{645}\u{62d}\u{645}\u{651}\u{62f}",
            "\u{645}\u{62d}\u{645}\u{62f}",
        ),
        // Hebrew with and without points.
        (
            "\u{5d3}\u{5b8}\u{5bc}\u{5d5}\u{5b4}\u{5d3}",
            "\u{5d3}\u{5d5}\u{5d3}",
        ),
        // Devanagari with either nasal sign.
        (
            "\u{91a}\u{93e}\u{901}\u{926}",
            "\u{91a}\u{93e}\u{902}\u{926}",
        ),
    ] {
        // As the names of the author and the verifier, whose other facts are the same.
        let mut roles = release("SIL 4");
        set(&mut roles, "people", "person", "des", "person", one);
        for role in ["designer", "implementer"] {
            set(&mut roles, "roles", "role", role, "person", one);
        }
        list_again(&mut roles, one, "identity", "ver@example.org");
        let again = format!("{one} again");
        set(&mut roles, "people", "person", &again, "person", other);
        set(&mut roles, "roles", "role", "verifier", "person", other);
        roles["people"]
            .as_array_mut()
            .expect("people")
            .retain(|row| row["person"] != "ver");
        assert_eq!(codes(&rail(&roles).items[0]), twice, "{one} {other}");

        // As two units of one organisation.
        let mut roles = release("SIL 4");
        set(
            &mut roles,
            "people",
            "person",
            "ass",
            "organisation",
            "Example Rail",
        );
        set(&mut roles, "people", "person", "ass", "unit", one);
        set(&mut roles, "people", "person", "des", "unit", other);
        assert_eq!(codes(&rail(&roles).items[0]), twice, "{one} {other}");
    }
}

#[trace("FR-503-AC-15")]
#[test]
fn a_common_second_spelling_does_not_tell_two_values_apart() {
    let twice = [FindingCode::SpellingUnclear, FindingCode::SpellingUnclear];
    // Every pair is checked, so that one that fails does not hide another.
    let mut told_apart = Vec::new();
    for (one, other) in [
        ("Łukasz", "Lukasz"),
        ("Søren", "Soren"),
        ("Đặng", "Dang"),
        ("Guðrun", "Gudrun"),
        ("Ħamid", "Hamid"),
        ("Ŧor", "Tor"),
        ("Weiß", "Weiss"),
        ("Bæk", "Baek"),
        ("Cœur", "Coeur"),
        ("Þor", "Thor"),
        ("Yıldız", "Yildiz"),
        ("Müller", "Mueller"),
        ("Håkon", "Haakon"),
        ("Søren", "Soeren"),
        ("O\u{2bc}Brien", "O'Brien"),
        ("علي", "على"),
        ("علي", "علی"),
        ("کریم", "كريم"),
        ("فاطمة", "فاطمه"),
        ("فاطمہ", "فاطمه"),
        ("علاء", "علا"),
        ("مح\u{645}\u{640}د", "محمد"),
    ] {
        // As the names of the author and the verifier, whose other facts are the same.
        let mut roles = release("SIL 4");
        set(&mut roles, "people", "person", "des", "person", one);
        for role in ["designer", "implementer"] {
            set(&mut roles, "roles", "role", role, "person", one);
        }
        list_again(&mut roles, one, "identity", "ver@example.org");
        let again = format!("{one} again");
        set(&mut roles, "people", "person", &again, "person", other);
        set(&mut roles, "roles", "role", "verifier", "person", other);
        roles["people"]
            .as_array_mut()
            .expect("people")
            .retain(|row| row["person"] != "ver");
        if codes(&rail(&roles).items[0]) != twice {
            told_apart.push(format!("people {one} {other}"));
        }

        // As two units of one organisation.
        let mut roles = release("SIL 4");
        set(
            &mut roles,
            "people",
            "person",
            "ass",
            "organisation",
            "Example Rail",
        );
        set(&mut roles, "people", "person", "ass", "unit", one);
        set(&mut roles, "people", "person", "des", "unit", other);
        if codes(&rail(&roles).items[0]) != twice {
            told_apart.push(format!("units {one} {other}"));
        }
    }
    assert_eq!(told_apart, Vec::<String>::new());
}

#[trace("FR-503-AC-6")]
#[test]
fn a_required_role_is_never_held_by_nobody() {
    // At SIL 0 the policy requires a tester and no rule names one.
    let tested_by = |name: &str| {
        let mut roles = release("SIL 0");
        for column in ["identity", "organisation", "unit", "reports_to"] {
            set(&mut roles, "people", "person", "tia", column, "unknown");
        }
        set(&mut roles, "people", "person", "tia", "person", name);
        set(&mut roles, "roles", "role", "tester", "person", name);
        rail(&roles)
    };
    // Every name is checked, so that one that fails does not hide another.
    let mut passed = Vec::new();
    for (name, code) in [
        ("unknown", FindingCode::PersonUnknown),
        ("unknown.", FindingCode::PersonUnknown),
        ("TBD", FindingCode::PersonUnknown),
        ("tbc", FindingCode::PersonUnknown),
        ("n/a", FindingCode::PersonUnknown),
        ("none", FindingCode::PersonUnknown),
        ("not known", FindingCode::PersonUnknown),
        ("Not applicable", FindingCode::PersonUnknown),
        ("-", FindingCode::PersonUnknown),
        ("?", FindingCode::PersonUnknown),
        // A name that states nothing else is stopped by the identity.
        ("N.N.", FindingCode::IdentityUnknown),
        ("to be named", FindingCode::IdentityUnknown),
        ("tia", FindingCode::IdentityUnknown),
    ] {
        let report = tested_by(name);
        let expected = [(code, vec!["tester"], vec![name])];
        if findings(&report.items[0]) != expected || report.outcome != Outcome::Missing {
            passed.push(name);
        }
    }
    assert_eq!(passed, Vec::<&str>::new());
}

#[trace("FR-503-AC-8")]
#[test]
fn a_level_at_which_no_row_applies_is_never_met() {
    // The levels written from the highest down, so that no row applies at SIL 4.
    let mut reversed = RAIL.clone();
    reversed["levels"].as_array_mut().expect("levels").reverse();
    // A level before all others, without rows.
    let mut added = RAIL.clone();
    added["levels"]
        .as_array_mut()
        .expect("levels")
        .insert(0, json!({"level": "QM"}));

    for (policy, level) in [(&reversed, "SIL 4"), (&added, "QM")] {
        let mut nobody = release(level);
        nobody["roles"] = json!([]);
        let mut author_verifies = release(level);
        set(
            &mut author_verifies,
            "roles",
            "role",
            "verifier",
            "person",
            "des",
        );
        // Without the approval, which another person signed.
        set(
            &mut author_verifies,
            "roles",
            "role",
            "verifier",
            "approval",
            "none",
        );
        for roles in [nobody, author_verifies, release(level)] {
            let report = run(policy, &roles, &trails()).expect("a report");
            assert_eq!(
                codes(&report.items[0]),
                [FindingCode::LevelWithoutRules],
                "{level}"
            );
            assert_eq!(report.outcome, Outcome::Missing, "{level}");
        }
    }
}
