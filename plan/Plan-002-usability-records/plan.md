# Plan 002: generic usability records

## Scope

Extend the existing safety module for three generic record kinds used to
describe human interaction and its safety consequences. Keep the FMEA and
fault-tree table presentation in private Dossier; the module only defines
records that any Quire consumer can use.

## Existing contracts and gaps

- Reuse `failure_mode` for the FMEA item's failure, effect, cause and detection
  analysis. Use existing hazards, risk estimates, controls and residual-risk
  decisions for the remaining table values. No parallel FMEA record is needed.
- No current type captures a planned user interaction, an erroneous action or
  omission, or an evaluation of how people use a system. Add these three types
  here because `spec-objects-safety` owns the related hazard and failure-mode
  contracts.
- Keep types, field names and synthetic records generic. The IEC 62366
  document profile and export rules remain in private Dossier.

## Types

| Type | Required structured values | Links | Multiplicity and reader rules |
|---|---|---|---|
| `use_scenario` | `scenario.user_goal`, `scenario.intended_actions`, `scenario.conditions` | `references` hazards. | One or more identity fields; links are authored references, never inferred. |
| `use_error` | `error.action_or_omission`, `error.consequence` | `references` one or more use scenarios, hazards, and controls. | One or more identity fields; at least one scenario, hazard, and control reference is required by the reader contract. |
| `usability_evaluation` | `evaluation.method`, `evaluation.evaluated_at`, `evaluation.scope`, `evaluation.result` | `references` one or more use scenarios and may reference use errors, hazards and controls. | One or more identity fields; dates and results are authored, never derived. |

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

## Dossier integration

Private Dossier will render existing failure-mode and risk records into FMEA
and fault-tree tables, and will consume these generic usability records for
the IEC 62366 document profile. It must not define duplicate source types.
