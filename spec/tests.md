---
id: TM-001
title: "spec-objects-safety Test Matrix"
type: TestMatrix
relationships:
  - target: "ix://agent-ix/spec-objects-safety/StR-001"
    type: covers
  - target: "ix://agent-ix/spec-objects-safety/US-001"
    type: covers
  - target: "ix://agent-ix/spec-objects-safety/FR-001"
    type: covers
  - target: "ix://agent-ix/spec-objects-safety/FR-002"
    type: covers
  - target: "ix://agent-ix/spec-objects-safety/FR-003"
    type: covers
  - target: "ix://agent-ix/spec-objects-safety/FR-004"
    type: covers
  - target: "ix://agent-ix/spec-objects-safety/FR-005"
    type: covers
  - target: "ix://agent-ix/spec-objects-safety/FR-006"
    type: covers
  - target: "ix://agent-ix/spec-objects-safety/FR-007"
    type: covers
  - target: "ix://agent-ix/spec-objects-safety/FR-008"
    type: covers
  - target: "ix://agent-ix/spec-objects-safety/FR-009"
    type: covers
  - target: "ix://agent-ix/spec-objects-safety/IT-001"
    type: covers
---
# Test Matrix

## Overview

The verification contract for the module: the object-type declaration
(FR-001) and the issue #2 semantic-module migration (US-001, FR-002..FR-006,
IT-001). Coverage is complete when every acceptance criterion, named
constraint, and NFR metric maps to at least one test case backed by a Rust
test naming it in an `Implements:` line or by an invalid case in
`tests/fixtures/invalid/` (amended 2026-12-20: before, a `@pytest.mark.trace`
tag).

## Test Matrix Rules

1. Every acceptance criterion and named constraint has at least one test case.
2. Both Properties forms (typed table, `sysml` fence) and both object types are tested.
3. Item-rule boundaries are tested at their allowed and refused edges (zero versus one identity field, a forbidden key present versus absent).
4. Every named refusal (unknown key, both forms, missing table, clause without a fence, non-`Identifier` token) has a failing fixture.
5. Every scored axis is tested at each member of its own scale, at each `EpistemicState` member, and at a member of a foreign scale.
6. The safety-specific edges are tested as their own rows: `not_assessed` is not `negligible`, `detection: none` is not `detection: not_assessed`, and `status: accepted` without provenance is refused.

## Requirements Traceability

### Stakeholder Requirement Coverage

| Stakeholder Req | Trace to US/FR | Test/Validation | Status |
|---|---|---|---|
| StR-001 | US-001, FR-001..FR-010 | StR-001-VC-1 by TC-003, StR-001-VC-2 by TC-063 | ✅ |

### User Story Coverage

| User Story | Acceptance Criteria | Test Cases | Status |
|---|---|---|---|
| US-001 | US-001-EX-1..3 (illustrative) implemented by FR-002..FR-008 | TC-036, TC-039, TC-061 | ✅ |

### Functional Requirement Coverage

| Functional Req | Acceptance Criteria | Test Cases | Status |
|---|---|---|---|
| FR-001 | FR-001-AC-1..4, AC-6, AC-7, FR-001-CON-1..2 | TC-002..TC-007, TC-046 | 🚧 AC-1's "declares no role" clause is unbacked; see Coverage Gaps |
| FR-002 | FR-002-AC-1..4, FR-002-AC-6..7, FR-002-AC-9, FR-002-CON-1..4 | TC-012..TC-025 | ✅ |
| FR-003 | FR-003-AC-1..6, FR-003-CON-1..2 | TC-026..TC-032 | ✅ |
| FR-004 | FR-004-AC-1..14, FR-004-CON-1..3 | TC-035..TC-047, TC-071, TC-072 | ✅ |
| FR-005 | FR-005-AC-1..10, FR-005-CON-1..3 | TC-048..TC-059 | ✅ |
| FR-006 | FR-006-AC-1, AC-2, AC-4, FR-006-CON-1 | TC-060, TC-061, TC-063, TC-064, TC-109 | ✅ |
| FR-007 | FR-007-AC-1..4 | TC-093..TC-095 | ✅ |
| FR-008 | FR-008-AC-1..5 | TC-096..TC-098 | ✅ |
| FR-009 | FR-009-AC-1..10 | TC-099..TC-102, TC-103..TC-107 | ✅ |
| FR-010 | FR-010-AC-1..7 | TC-110..TC-116 | ✅ |
| FR-011 | FR-011-AC-1..5 | TC-117..TC-121 | 🚧 |
| FR-203 | FR-203-AC-15 | TC-108 | ✅ |

### Integration Test Coverage

| Integration Test | Success Criteria | Test Cases | Coverage Status |
|---|---|---|---|
| IT-001 | IT-001-SC-01..06 | TC-070 | 🚧 manual since 2026-12-20 |

## Test Case Summary

| Test ID | Title | Type | Priority | Traces To | Status |
|---------|-------|------|----------|-----------|--------|
| TC-002 | The manifest declares exactly `hazard` and `failure_mode`, each with a `data_schema` and `allowed_links` | Unit | P0 | FR-001-AC-1 | ✅ |
| TC-003 | `hazard` requires Condition plus an Assessment table; `failure_mode` requires Description plus an Analysis table, and the two shapes differ | Unit | P0 | FR-001-AC-2, FR-001-AC-3 | ✅ |
| TC-004 | Every lexicon entry is exactly `{definition: <text>}`, asserted structurally | Unit | P0 | FR-001-AC-6 | ✅ |
| TC-005 | Each object type ships a skeleton supplying every heading its contract requires | Unit | P0 | FR-001-AC-4 | ✅ |
| TC-006 | Retired (2026-12-20) with the Python package: the npm package root is the module, and no importable resource data ships | Inspection | P1 | FR-001-AC-4 | ✅ retired |
| TC-007 | Every `allowed_links` verb exists in the iso edge vocabulary as a forward key or a declared inverse label | Unit | P0 | FR-001-AC-7, FR-001-CON-2 | ✅ |
| TC-010 | Bidirectional hazard coverage is manifest data: three independently tunable relations (the hazard and failure-mode relations `incoming`, the NFR relation `outgoing`), `arises_from` acyclic | Unit | P0 | FR-003-AC-5 | ✅ |
| TC-011 | Every relation names an object type this module declares or an archetype `spec-artifacts-iso` declares, and a verb the iso vocabulary carries | Unit | P0 | FR-006-AC-4 | ✅ |
| TC-013 | Every shipped schema declares the 2020-12 `$schema` and the `$id` matching its file name | Unit | P0 | FR-002-AC-2 | ✅ |
| TC-014 | Every `$ref` resolves to a shipped sibling or to semantic-core | Unit | P0 | FR-002-AC-3 | ✅ |
| TC-015 | `make schemas-check` exits zero on the committed tree and non-zero naming a mutated schema | Integration | P1 | FR-002-AC-4 | ✅ |
| TC-017 | Retired (2026-12-20) with the Python wheel | Inspection | P1 | FR-002-AC-6 | ✅ retired |
| TC-018 | The packed npm tarball carries `manifest.yaml` and a sibling `schemas/<Model>.json`, and `postpack` leaves no staged copy at the repository root | Integration | P1 | FR-002-AC-7 | ✅ |
| TC-020 | `make schemas-check` names a stale committed schema with no emitted counterpart and writes nothing | Integration | P1 | FR-002-AC-9 | ✅ |
| TC-021 | Two generator runs over one source are byte-identical | Integration | P1 | FR-002-CON-3 | ✅ |
| TC-022 | The build uses the official emitter only and no emitted file is hand-edited | Integration | P2 | FR-002-CON-1 | ✅ |
| TC-023 | No `.npmrc`, no `file:`/`link:` dependency in `package.json` | Unit | P2 | FR-002-CON-2 | ✅ |
| TC-024 | `package-lock.json` resolves every package from `registry.npmjs.org` and none from `npm.ix` | Unit | P2 | FR-002-CON-4 | ✅ |
| TC-026 | The `semantic` block equals the eight admitted keys and `exports` equals the two types | Unit | P0 | FR-003-AC-1, FR-003-CON-1 | ✅ |
| TC-030 | Every type validates and extracts in the strict test corpus, and `quire validate` reports no `semantic.*` load failure on any skeleton | Integration | P0 | FR-003-AC-4 | ✅ |
| TC-032 | An unknown `semantic` key, a non-`<org>/<repo>` `package`, an unregistered `targets` value are each refused by the loader against a loading control | Unit | P0 | FR-003-AC-6 | ✅ |
| TC-035 | `Hazard.json` and `FailureMode.json` differ in a required key, a forbidden key or an item rule; neither is `type: object` only | Unit | P0 | FR-004-AC-1 | ✅ |
| TC-036 | Hazard: an identity record validates; the identity flag removed fails; no `fields` fails | Integration | P0 | FR-004-AC-2 | ✅ |
| TC-037 | Failure mode: an identity record validates; `assessment`, `context` or `operations` each fail | Integration | P0 | FR-004-AC-3 | ✅ |
| TC-038 | Hazard: a record carrying `analysis` fails and one carrying `operations` fails | Integration | P0 | FR-004-AC-4 | ✅ |
| TC-039 | Assessment: a missing `severity`, a missing `likelihood` or an empty `rationale` fails; `severity: not_assessed` validates and is not `negligible` | Integration | P0 | FR-004-AC-5 | ✅ |
| TC-040 | Every scored axis accepts each member of its own scale and each `EpistemicState` member, rejects a foreign scale's member, and shares no member with `EpistemicState` | Property | P0 | FR-004-AC-6 | ✅ |
| TC-041 | No shipped schema declares a `default`, a `controls` key or a `mitigations` key | Unit | P0 | FR-004-AC-7 | ✅ |
| TC-042 | `status: accepted` fails without `provenance`, fails without the `assessment`/`analysis` being accepted, and validates only with both; `status: identified` validates with neither | Integration | P0 | FR-004-AC-8 | ✅ |
| TC-043 | A hazard record with no `relations` validates, and one with an `arises_from` relation validates | Integration | P1 | FR-004-AC-9 | ✅ |
| TC-044 | No module schema redeclares a semantic-core model; every grammar item is a `$ref` to semantic-core | Unit | P1 | FR-004-AC-10, FR-004-CON-1 | ✅ |
| TC-045 | `detection: none` and `detection: not_assessed` are both accepted and are distinct values | Integration | P0 | FR-004-AC-11 | ✅ |
| TC-046 | A record that validates carries no status, no score and no acceptance the document did not state | Integration | P0 | FR-004-CON-2, FR-001-CON-1 | ✅ |
| TC-047 | No schema constraint was relaxed to make a fixture or skeleton pass, and every record and value schema is sealed by both `unevaluatedProperties` and `additionalProperties` | Unit | P1 | FR-004-CON-3, FR-004-AC-13 | ✅ |
| TC-072 | No shipped schema names an ASIL, a SIL or any other integrity level, and `Severity` is the four-band harm scale | Unit | P0 | FR-004-AC-14 | ✅ |
| TC-048 | All four skeletons validate with no error | Integration | P0 | FR-005-AC-1 | ✅ |
| TC-049 | Table and `sysml` skeletons extract to identical normalized fields with the recorded forms | Integration | P0 | FR-005-AC-2, FR-005-CON-2 | ✅ |
| TC-050 | In the test corpus every declaration extracts with zero diagnostics and zero unresolved tokens | Integration | P0 | FR-005-AC-3 | ✅ |
| TC-051 | Availability per skeleton is `fields: available`, `clauses: available`, `operations: not_applicable` | Integration | P1 | FR-005-AC-4 | ✅ |
| TC-052 | Every invalid case fails strict validation with each diagnostic its `expected-diagnostic.txt` names; all seven named cases exist | Integration | P0 | FR-005-AC-5 | ✅ |
| TC-053 | Every skeleton H2 is a heading a locator names, and every required heading is present | Unit | P1 | FR-005-AC-6 | ✅ |
| TC-054 | Every skeleton is placeholder-free with non-empty asserted sections | Unit | P2 | FR-005-AC-7 | ✅ |
| TC-055 | Skeleton titles are distinct `Identifier`s outside `KernelScalar`, and `object` equals `type` | Unit | P1 | FR-005-AC-8 | ✅ |
| TC-056 | No `## Properties` row names a column of the same type's `Assessment` or `Analysis` table | Unit | P1 | FR-005-AC-9 | ✅ |
| TC-057 | With the Quire CLI absent every Quire test fails naming `make modules`, and no test skips | Inspection | P0 | FR-005-AC-10, FR-005-CON-3 | ✅ |
| TC-058 | A Properties section holding both forms is refused at the second form | Integration | P1 | FR-005-CON-2 | ✅ |
| TC-059 | The tracked tree holds no `corpus/` path, no `fixtures/semantic-module` path and no `/vendor/` path; an empty listing fails the gate rather than passing it | Static | P2 | FR-005-CON-1 | ✅ |
| TC-060 | The manifest declares exactly `hazard` and `failure_mode` | Unit | P0 | FR-006-AC-1 | ✅ |
| TC-061 | No schema declares `controls` or `mitigations`, and every cross-module reference is a `SemanticId` | Unit | P0 | FR-006-AC-2 | ✅ |
| TC-063 | Every `allowed_links` and `traceability` verb exists in the iso edge vocabulary | Unit | P0 | FR-006-AC-4 | ✅ |
| TC-064 | No safety-only synonym is minted for a verb or a type another module declares | Unit | P1 | FR-006-CON-1 | ✅ |
| TC-109 | Pending ISO risk verbs used by safety archetypes are registered in the local edge vocabulary | Unit | P1 | FR-006-AC-4 | ✅ |
| TC-093 | A fixture `control` mitigating a fixture `hazard` and a `failure_mode` yields no `disallowed-edge-target` | Integration | P0 | FR-007-AC-1, FR-007-AC-2 | ✅ |
| TC-094 | `quire validate --okf --strict` over a `control` mitigating an undeclared bare id exits non-zero and names the control path, `mitigates` and the id | Integration | P0 | FR-007-AC-3 | ✅ |
| TC-095 | A `control` mitigating an `asset` is still reported `disallowed-edge-target` naming `asset` | Integration | P0 | FR-007-AC-4 | ✅ |
| TC-096 | `unmitigated-hazard` fires once for the unmitigated hazard, clears when the edge is added, and fires per hazard when none is mitigated | Integration | P0 | FR-008-AC-1, FR-008-AC-3, FR-008-AC-4 | ✅ |
| TC-097 | `unmitigated-failure-mode` fires once for the unmitigated failure mode | Integration | P0 | FR-008-AC-2 | ✅ |
| TC-098 | `--severity trace:unmitigated-hazard=error` fails the run while failure-mode findings stay warnings | Integration | P0 | FR-008-AC-5 | ✅ |
| TC-099 | The manifest declares the `NFR` required relation with `where` on `quality_attribute` = `safety`, `mitigates`, `to: [hazard, failure_mode]`, outgoing, `unjustified-safety-nfr` | Unit | P0 | FR-009-AC-1 | ✅ |
| TC-100 | A `safety` NFR with no `mitigates` edge yields exactly one `unjustified-safety-nfr` finding naming the NFR and `safety`, exit 0 | Integration | P0 | FR-009-AC-2 | ✅ |
| TC-101 | The same NFR with a `mitigates` edge to a hazard in the same repository yields no finding; an NFR with another `quality_attribute` and no edge yields none | Integration | P0 | FR-009-AC-3, FR-009-AC-4 | ✅ |
| TC-102 | Under `--okf --strict` the finding stays a `warning:` and is not an error from this rule, and `--severity trace:unjustified-safety-nfr=error` exits non-zero | Integration | P1 | FR-009-AC-5 | ✅ |
| TC-103 | A safety NFR with a `mitigates` edge to a failure_mode in the same repository yields no finding | Integration | P0 | FR-009-AC-6 | ✅ |
| TC-104 | `quire validate --okf --repo o/a=… --repo o/b=…` with the NFR in `o/a` mitigating a hazard in `o/b` yields no finding | Integration | P0 | FR-009-AC-7 | ✅ |
| TC-105 | An NFR whose only `mitigates` edge targets a threat yields the finding | Integration | P0 | FR-009-AC-8 | ✅ |
| TC-106 | An NFR whose only `mitigates` edge targets a hazard in a repository not named by `--repo` yields the finding | Integration | P0 | FR-009-AC-9 | ✅ |
| TC-107 | `hazard-has-mitigation` and `failure-mode-has-mitigation` both still declare `to: []` | Unit | P1 | FR-009-AC-10 | ✅ |
| TC-110 | `hazard` `arises_from` targets are exactly failure_mode, soup_record, threat, vulnerability, control | Unit | P0 | FR-010-AC-1 | ✅ |
| TC-111 | `failure_mode` `references` includes `systems-part`, `failure_mode` and `hazard` | Unit | P0 | FR-010-AC-2 | ✅ |
| TC-112 | No cause or part type is declared locally, `failure_mode` has no `arises_from`, and `arises_from` is the only acyclic edge | Unit | P1 | FR-010-AC-3, FR-010-AC-4 | ✅ |
| TC-113 | A hazard with an `arises_from` edge to each cause type validates without an edge diagnostic | Integration | P0 | FR-010-AC-5 | ✅ |
| TC-114 | With spec-objects-architecture loaded, a failure mode referencing a real part validates and a reference to an undeclared part is dangling | Integration | P0 | FR-010-AC-2 | ✅ |
| TC-115 | No required relation obliges a hazard to carry an outgoing `arises_from`, and a lone hazard validates | Unit | P1 | FR-010-AC-6 | ✅ |
| TC-116 | No Hazard or FailureMode schema key is named for a cause, severity, likelihood or acceptability beyond `assessment` | Unit | P1 | FR-010-AC-7 | ✅ |
| TC-117 | The three generic interaction types are exported with distinct generated schemas and existing relationship declarations | Unit | P0 | FR-011-AC-1, FR-011-AC-2 | 🚧 |
| TC-118 | A use error references its scenario, hazard and control, and an evaluation references the scenario and error in the valid corpus | Integration | P0 | FR-011-AC-3 | 🚧 |
| TC-119 | A use-error reference to a missing bundle artifact and one to an unsupported target type are refused | Integration | P0 | FR-011-AC-4 | 🚧 |
| TC-120 | The three new skeletons validate as shipped | Integration | P0 | FR-011-AC-5 | 🚧 |
| TC-121 | The three schemas match TypeSpec output | Static | P0 | FR-011-AC-1, FR-011-AC-5 | 🚧 |
| TC-108 | The composed `RiskEstimate` data schema accepts its top-level frontmatter `phase` and rejects unsupported or missing values | Unit | P1 | FR-203-AC-15 | ✅ |
| TC-070 | Quoin install roundtrip: install, list, load through Quire, validate a skeleton, restore the catalog | Manual | P1 | IT-001-SC-01, IT-001-SC-02, IT-001-SC-03, IT-001-SC-04, IT-001-SC-05, IT-001-SC-06 | 🚧 run by hand; its pytest harness left with the Python tooling (2026-12-20) |
| TC-071 | Each ordinal scale's emitted enum equals the stated member list, and each advisory lint allow-list is its scale plus the three epistemic states | Unit | P0 | FR-004-AC-12 | ✅ |

## Test Environment

Every `Integration` row that names Quire runs against the Quire CLI that FR-005
Inputs pins in `tools/package.json` with the upstream modules the test corpus
loads, installed from public npm by `make modules`; `make test` runs the Rust
suites in `tests/*.rs` with cargo. The suite **fails** rather than skips when
the CLI is absent, so no row here can be reported green without the engine
under test.

(Amended 2026-12-20.) The pytest suites, `tests/` and `tests_integration/`,
were removed with the Python tooling. Every row whose check Quire can observe
runs as a case in `tests/fixtures/invalid/` over the strict corpus
`tests/fixtures/valid/` or as a Rust test (`records`, `skeletons`,
`manifest`); the former `tests_integration/` rows (TC-093..TC-106, TC-113,
TC-114 and the FR-1xx..FR-4xx bundle rows) are cases now, and their tunability
rows are one `manifest` test. Checks over the manifest text, the emitted schema
files, keys the extractor does not populate, and the repository tree (TC-002,
TC-004, TC-007, TC-010, TC-011, TC-013, TC-014, TC-018, TC-020..TC-024, TC-026,
TC-035, TC-038, TC-041, TC-042, TC-044, TC-046, TC-047, TC-053..TC-056, TC-059,
TC-060, TC-061, TC-063, TC-064, TC-071's enum half, TC-072, TC-099, TC-107,
TC-109..TC-112, TC-115, TC-116, and the schema-only halves of TC-036, TC-037,
TC-039, TC-040, TC-043, TC-045 and TC-108) keep their history here but have no
running test; they are verified by inspection, and `make lint` still runs the
schema drift gate of TC-015. The Quoin rows (TC-070 and the FR-104/FR-105 report
contracts) need a Quoin build this repository does not pin and are run by hand.

Conformance to the FR-035 module-manifest schema is observed where that schema
is applied: Quire's registry loader (TC-030, TC-032) and `quoin module install`
(IT-001), each of which carries it, and `filament-core-service` at activation.
This repository holds no copy of it to judge the manifest against (PLAT-902).
`spec-artifacts-iso` remains a dev dependency for a different reason: TC-007 and
TC-011 read the shared `edge_types` vocabulary from its own manifest, which it
owns under its FR-004.

Rows over the record keys the extractor does not populate (`context`, `status`,
`provenance`, `evidence`) were verified against hand-built records, not
extracted ones — TC-036 through TC-046 in particular. Those records left with
the Python tooling (2026-12-20); the keys are verified by inspection of the
emitted schemas, which is schema evidence, not extraction evidence. The Quire
CLI extracts `assessment` and `analysis`, so the test corpus checks those
through documents. The
mapping that would populate them is `agent-ix/quoin#335`.

## Coverage Gaps

Every acceptance criterion, constraint, and metric above has a row backed by a
tagged test, with two recorded exceptions:

1. **FR-001-AC-1** says the object types "declare no role", but TC-002 asserts only `data_schema` and `allowed_links`; nothing tests the no-role clause.
2. **FR-003-AC-6** (TC-032) — closed 2026-12-20: the Quire CLI names the
   offending key, package or target in each refusal, and the test asserts it.

The incoming `mitigates` edge is no longer a gap: it is authored from the control end.
`spec-objects-security`'s `control` admits `hazard` and `failure_mode` as
`mitigates` targets (its FR-007), so the two `required_relations` can be
satisfied without a diagnostic. TC-093..TC-098 (now invalid cases and a
`manifest` test) show
the edge accepted, the dangling target failing under `--okf --strict`, and
`unmitigated-hazard` and `unmitigated-failure-mode` firing on one fixture and
staying silent on another. They need the `quire` CLI, which `make modules`
installs, and they landed after `agent-ix/spec-objects-security` FR-007 and
the strict dangling-reference exit of `agent-ix/quire-cli` FR-014-AC-11. TC-010
still asserts the model as *data* only.

Two evidence-plan artifacts are absent and are carried by the plan rather than
by this matrix: no `SuiteRegistry` document declares a producer for the `Unit`,
`Integration`, `Static` and `Property` evidence kinds. There is no missing
`Inspections` document, because no obligation in this bundle is discharged by a
human procedure: the four constraints that read `Inspection` at the start of the
review round are each backed by an automated test, and their Verification cells
now say `Test`. TC-059 is the one row that stays `Static` — it inspects the
tracked file list — and it too runs as a test.

(Amended 2026-12-20.) With the pytest suite removed, TC-059 and the other rows
that Test Environment lists as verified by inspection have no automated test;
no `Inspections` document records that procedure yet.
