# Plan 002: generic usability records

## Scope

Extend the existing safety module for three generic record kinds used to
describe human interaction and its safety consequences. The module defines
records that any Quire consumer can use; consumers may render those records in
reports or tables.

## Existing contracts and gaps

- Reuse `failure_mode` for the FMEA item's failure, effect, cause and detection
  analysis. Use existing hazards, risk estimates, controls and residual-risk
  decisions for the remaining table values. No parallel FMEA record is needed.
- No current type captures a planned user interaction, an erroneous action or
  omission, or an evaluation of how people use a system. Add these three types
  here because `spec-objects-safety` owns the related hazard and failure-mode
  contracts.
- Keep types, field names and synthetic records generic. Presentation choices
  belong to consumers.

## Types

| Type | Required structured values | Links | Multiplicity and reader rules |
|---|---|---|---|
| `use_scenario` | `scenario.user_goal`, `scenario.intended_actions`, `scenario.conditions` | `references` hazards. | One or more identity fields; links are authored references, never inferred. |
| `use_error` | `error.action_or_omission`, `error.consequence` | `references` use scenarios, hazards, and controls. | One or more identity fields; consumers check for at least one link of each required target type and report incomplete records as incomplete, not as complete evaluations. |
| `usability_evaluation` | `evaluation.method`, `evaluation.evaluated_at`, `evaluation.scope`, `evaluation.result` | `references` use scenarios and may reference use errors, hazards and controls. | One or more identity fields; consumers require at least one scenario link and report a missing link as an incomplete record, not a complete evaluation. Date and result are authored, never derived. |

Use the existing `references` verb; add no vocabulary. The manifest owns the
allowed target types. TypeSpec is the only source of JSON Schema; generated
schemas must not be edited by hand. Add generic skeletons and a valid fixture
with a use error linked to its scenario, hazard and control.

## Build order and verification

1. Add FR-011 and its acceptance criteria.
2. Add the TypeSpec models and regenerate the three schemas.
3. Export the types in the manifest and add skeletons and valid/invalid
   fixtures for required identity and trace links.
4. Run schema generation check and the focused module tests in one build
   request held by the lead; no cargo build is queued by the coder.

## Consumer integration

Downstream consumers may render the existing failure-mode and risk records and
these generic usability records in their own report formats. They must not
define duplicate source types.
