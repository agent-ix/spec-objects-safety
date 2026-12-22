---
id: FR-011
title: "Human interaction safety records use generic scenario, error and evaluation types"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-safety/StR-001"
    type: "satisfies"
  - target: "ix://agent-ix/spec-objects-safety/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-safety/FR-006"
    type: "depends_on"
---
# FR-011: Human interaction safety records use generic scenario, error and evaluation types

## Description

Tracked by Linear PLAT-2429. The module SHALL provide generic records for a
planned or observed use scenario, an erroneous action or omission during use,
and an evaluation of one or more scenarios. These records supplement the
existing failure-mode and hazard types. They SHALL carry authored properties
and links. Validation SHALL NOT create a safety judgement. Evaluation SHALL
NOT create a safety judgement.

## Behavior

- The module SHALL export `use_scenario`, `use_error` and
  `usability_evaluation` with a distinct generated schema for each type.
- A `use_scenario` SHALL carry a `scenario` object with non-empty
  `user_goal`, `intended_actions` and `conditions` values.
- A `use_error` SHALL carry an `error` object with non-empty
  `action_or_omission` and `consequence` values.
- A `usability_evaluation` SHALL carry an `evaluation` object with non-empty
  `method`, `scope` and `result` values, and an `evaluated_at` RFC 3339
  date-time with an explicit offset. Non-zero offsets are accepted as authored.
- Each type SHALL require at least one identity field.
- Each type SHALL admit the shared relation declarations.
- Each type SHALL admit the shared clause declarations.
- `use_scenario` SHALL allow `references` links to `hazard`.
- `use_error` SHALL allow `references` links to `use_scenario`, `hazard` and
  `control`. A consumer SHALL check that a use-error record names at least one
  scenario, affected hazard and addressing control. An incomplete link set
  SHALL be reported as incomplete and SHALL NOT be treated as a complete
  evaluation.
- `usability_evaluation` SHALL allow `references` links to `use_scenario`,
  `use_error`, `hazard` and `control`.
- A consumer SHALL check that an evaluation names at least one scenario. If it
  does not, the consumer SHALL report an incomplete record rather than a
  complete evaluation.
- The module SHALL reuse the existing `references` verb.
- The module SHALL add no new edge verb.
- The module SHALL NOT declare a copy of the upstream `hazard` type.
- The module SHALL NOT declare a copy of the upstream `control` type.
- TypeSpec SHALL be the only source of the generated schemas. Skeletons and
  fixtures SHALL use synthetic, product-neutral names and authored values.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-011-AC-1 | The manifest exports the three new types and each points to its own generated schema; each schema requires `fields` and its structured value object, requires at least one identity field, and rejects unknown top-level members. | Test |
| FR-011-AC-2 | The manifest declares exactly the `references` targets stated here for each type; no other verb or target is admitted. | Test |
| FR-011-AC-3 | The valid corpus contains a use scenario, a use error referencing that scenario, an existing hazard and an existing control, and an evaluation referencing the scenario and error; strict validation passes. | Test |
| FR-011-AC-4 | The missing-target case reports `semantic.invalid-model-cell` and `MISSING-HAZARD-001`; the unsupported-target case reports `semantic.invalid-model-cell` and `RMP-001`. | Test |
| FR-011-AC-5 | Each of the three new starter skeletons validates as shipped. | Test |
| FR-011-AC-6 | Every generated schema matches TypeSpec output. | Test |

## Dependencies

- **Upstream**: [FR-001](./FR-001-safety-object-types.md), [FR-006](./FR-006-cross-module-references.md)
- **Downstream**: consumers that render safety records as reports or tables.
