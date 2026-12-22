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
and an evaluation of one or more scenarios. These records supplement, rather
than replace, the existing failure-mode and hazard types. They SHALL carry
authored properties and links; validation or evaluation SHALL NOT create a
safety judgement.

## Behavior

- The module SHALL export `use_scenario`, `use_error` and
  `usability_evaluation` with a distinct generated schema for each type.
- A `use_scenario` SHALL carry a `scenario` object with non-empty
  `user_goal`, `intended_actions` and `conditions` values.
- A `use_error` SHALL carry an `error` object with non-empty
  `action_or_omission` and `consequence` values.
- A `usability_evaluation` SHALL carry an `evaluation` object with non-empty
  `method`, `scope` and `result` values, and an `evaluated_at` UTC date-time.
- Each type SHALL require at least one identity field and SHALL admit the
  shared relation and clause declarations.
- `use_scenario` SHALL allow `references` links to `hazard`.
- `use_error` SHALL allow `references` links to `use_scenario`, `hazard` and
  `control`. A usable use-error record names its scenario, affected hazard and
  addressing control; this cross-record rule is verified in the consumer
  fixture because the local schema cannot resolve links across repositories.
- `usability_evaluation` SHALL allow `references` links to `use_scenario`,
  `use_error`, `hazard` and `control`.
- The module SHALL reuse the existing `references` verb and SHALL add no new
  edge verb. It SHALL NOT declare copies of the upstream `hazard` or `control`
  types.
- TypeSpec SHALL be the only source of the generated schemas. Skeletons and
  fixtures SHALL use synthetic, product-neutral names and authored values.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-011-AC-1 | The manifest exports the three new types and each points to its own generated schema; each schema requires `fields` and its structured value object, requires at least one identity field, and rejects unknown top-level members. | Test |
| FR-011-AC-2 | `use_scenario`, `use_error` and `usability_evaluation` each declare only the existing `references` verb and the target lists stated in this requirement. | Test |
| FR-011-AC-3 | The valid corpus contains a use scenario, a use error referencing that scenario, an existing hazard and an existing control, and an evaluation referencing the scenario and error; strict validation passes. | Test |
| FR-011-AC-4 | A use error link to a missing bundle artifact and a link to a bundle artifact whose type is outside the declared `allowed_links` are each refused with `semantic.invalid-model-cell`. | Test |
| FR-011-AC-5 | Every shipped skeleton validates, and every generated schema matches TypeSpec output. | Test |

## Dependencies

- **Upstream**: [FR-001](./FR-001-safety-object-types.md), [FR-006](./FR-006-cross-module-references.md)
- **Downstream**: PLAT-2429's private Dossier FMEA, fault-tree and usability export.
