---
id: FR-005
title: "Ship the skeletons as executable typed fixtures with negative counterparts"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-safety/US-001"
    type: "implements"
  - target: "ix://agent-ix/spec-objects-safety/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-071"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-072"
    type: "depends_on"
---
# FR-005: Ship the skeletons as executable typed fixtures with negative counterparts

## Description

Each object type's authoring skeleton SHALL be a document the engine validates
and extracts, declaring its fields in the typed `## Properties` table with a
`sysml` alternate and its clauses as `ocl` fences under `## Invariants`, and
each named refusal SHALL have a fixture that fails for that reason, so the
shipped teaching example and the shipped contract cannot disagree.

## Inputs

- The Quire CLI (`quire validate`, `quire extract --semantic`, `quire lint`),
  pinned in the `Makefile`; the upstream modules the test corpus loads are pinned in
  `tools/package.json`, and the Security module in the `Makefile`.
- The emitted schemas of [FR-002](./FR-002-emitted-json-schemas.md) and the
  manifest of [FR-003](./FR-003-semantic-manifest-contract.md).
- The typed-table and `sysml` cell grammars of quoin FR-071 and the clause
  mapping of quoin FR-072.

## Outputs

- `spec_objects_safety/skeletons/{hazard,failure_mode}.md` and their
  `.sysml.md` alternates.
- The test corpus `tests/fixtures/valid/` and the invalid cases
  `tests/fixtures/invalid/<case>/`, one per named refusal, each holding the
  files it changes or adds and an `expected-diagnostic.txt` naming the
  diagnostics it must produce.

## Behavior

- Every skeleton SHALL validate through `quire validate` with zero errors.
- Every skeleton SHALL declare at least one field flagged `identity` in its `## Properties` table.
- Each object type SHALL ship a `.sysml.md` alternate declaring exactly the same fields as its table form.
- The two forms SHALL extract to identical normalized `fields`, with `fieldsForm` `table` and `fence` respectively.
- No artifact SHALL carry both Properties forms.
- When an artifact carries a second Properties form, the engine SHALL refuse the document at that form.
- Every skeleton SHALL declare its clauses as one `ocl` fence under one `### <clauseId>` heading each.
- Every extracted clause SHALL carry a source span.
- Every H2 heading in a skeleton SHALL be a heading some manifest locator names.
- Every heading a required locator names SHALL be present in the skeleton.
- The `## Properties` table SHALL NOT restate a value the `## Assessment` or `## Analysis` table already carries, so the document has one home per fact.
- No skeleton SHALL carry an angle-bracket placeholder token. A judgement or decision skeleton MAY carry valid demonstrative values if an adjacent comment explicitly says the values are fictional examples that must be replaced before use, and says they are not an assessment, decision or approval.
- Every asserted section of a skeleton SHALL hold at least 200 characters of body text, so the shipped example teaches the form rather than gesturing at it.
- Skeleton titles SHALL be distinct `Identifier`s outside the kernel-scalar set.
- Each skeleton's frontmatter `object` SHALL equal its `type`.
- The negative fixtures SHALL cover: a hazard with no identity row, a failure mode with no identity row, both Properties forms in one artifact, a non-`Identifier` type token, a hazard with no `Assessment` table, a clause heading with no fence, and an `Analysis` table missing the `Detection` column.
- Every invalid case SHALL state why it must fail, in a comment in its document or in its name, and name in `expected-diagnostic.txt` the diagnostics it must raise.
- Every invalid case SHALL fail `quire validate --okf --strict` over the valid corpus.
- Every invalid case SHALL name, beside a bare code, a substring of the diagnosis (the schema location, column or edge), so the case fails with a diagnosis rather than a bare code. (Amended 2026-12-20: the negative fixtures and their `expect`/`because` frontmatter became invalid cases with the Python tooling's removal.)
- No change under this requirement SHALL touch a corpus repository, a vendored corpus fixture, or a sibling module.
- The test that enforces the clause above SHALL assert over the tracked tree rather than over a diff against a moving ref, so the gate answers the same on any branch.
- The Quire tests SHALL fail, never skip, when the Quire CLI is absent, naming `make modules`.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-005-CON-1 | This repository SHALL track no `corpus/` path, no `fixtures/semantic-module` path and no `/vendor/` path. (Amended 2026-12-20: verified by inspection of the tracked tree; the pytest tree assertion left with the Python tooling.) | Scope | Inspection |
| FR-005-CON-2 | One artifact carries one Properties form; the alternate is a separate file, never a second block. | Authoring | Test |
| FR-005-CON-3 | A missing engine SHALL fail the suite, never skip it: a skipped row is not coverage. | Integrity | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-005-AC-1 | Every exported skeleton validates with zero errors as shipped. | Test |
| FR-005-AC-2 | For each object type the table and `sysml` skeletons extract to identical normalized `fields`, with `fieldsForm` `table` and `fence`. | Test |
| FR-005-AC-3 | In a bundle holding the skeletons' declarations (the test corpus) every declaration extracts with zero diagnostics and zero unresolved type tokens. | Test |
| FR-005-AC-4 | Availability per skeleton is `fields: available`, `clauses: available`, `operations: not_applicable`, matching the locators the type declares. | Test |
| FR-005-AC-5 | Every invalid case fails strict validation with findings carrying each line of its `expected-diagnostic.txt`, and all seven named cases exist. | Test |
| FR-005-AC-6 | Every skeleton H2 is a heading a manifest locator names, and every required heading is present. (Amended 2026-12-20: Quire reports a missing required heading, which the invalid cases check; it does not report an unasserted one, so that half is verified by inspection.) | Inspection |
| FR-005-AC-7 | Every skeleton contains no angle-bracket placeholder and its body outside frontmatter and comments exceeds 200 characters. Demonstrative judgement or decision values are identified as fictional and not usable evidence. | Inspection |
| FR-005-AC-8 | Skeleton titles are distinct `Identifier`s outside `KernelScalar`, and `object` equals `type` in every skeleton frontmatter. (Amended 2026-12-20: verified by inspection.) | Inspection |
| FR-005-AC-9 | No `## Properties` row names a column of the `## Assessment` or `## Analysis` table of the same type. (Amended 2026-12-20: verified by inspection.) | Inspection |
| FR-005-AC-10 | With the Quire CLI absent, the Quire tests fail naming `make modules`; none is skipped. (Amended 2026-12-20: before, the Quire wheel and `poetry install`.) | Inspection |

## Dependencies

- **Upstream**: [FR-003](./FR-003-semantic-manifest-contract.md), [FR-004](./FR-004-type-distinct-safety-schemas.md); quoin FR-071/FR-072
- **Downstream**: none in this module; generated-language fixtures are gated on `agent-ix/quoin#290`
