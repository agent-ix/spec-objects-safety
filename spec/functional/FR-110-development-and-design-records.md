---
id: FR-110
title: "Record software development, configuration management and design reviews"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-safety/StR-001"
    type: "satisfies"
  - target: "ix://agent-ix/spec-objects-safety/FR-108"
    type: "extends"
---
# FR-110: Record software development, configuration management and design reviews

## Description

The module declares person-authored records for the software development plan,
the configuration management plan and each design review. Plans state the
project's approach and planned activities. A design review names its scope and
decision and records the independence, decision and sign-off of every attendee.
The module does not claim that a plan was executed or a design was approved.

## Inputs

- A `software_development_plan`, `configuration_management_plan` or
  `design_review` document authored by the project.
- The module manifest and emitted JSON schemas.

## Outputs

- A validated record, or a validation failure naming the section/table and
  offending column.
- No shipped project plan or real design review.

## Behavior

- `software_development_plan` SHALL require a Development approach table with
  `Objective`, `Scope` and `Method`, plus a Lifecycle activities table with
  `Phase`, `Activity`, `Responsibility` and `Deliverable`. Its Lifecycle
  practices table identifies the corresponding PLAT-2364 source record id.
- `configuration_management_plan` SHALL require a Configuration items table
  with `Item`, `Identifier`, `Type` and `Baseline`, plus a Change control table
  with `Change`, `Review authority`, `Decision` and `Implementation and
  verification`. Its Lifecycle practices table identifies the corresponding
  PLAT-2364 source record id.
- `design_review` SHALL require exactly one Review row with `Review`, `Date`,
  `Scope` and `Decision`, and at least one Participants row with `Attendee`,
  `Role`, `Independent`, `Decision` and `Signed`.
- Each participant's independence is explicitly `yes` or `no`; their decision
  is explicitly `accepted`, `accepted_with_actions` or `rejected`; and each
  participant's sign-off is explicitly `yes`.
- Participant decisions are independent of the overall review decision and of
  decisions recorded for other participants.
- Required values cannot be blank or an unfilled placeholder. No plan status,
  review decision or approval is inferred or defaulted.
- The package contains only clearly identified fictional examples.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-110-AC-1 | The module exports all three types with emitted schemas and valid fictional starting records. | Test |
| FR-110-AC-2 | Missing or placeholder plan table values fail with diagnostics naming their table and column. | Test |
| FR-110-AC-3 | A design review refuses a missing attendee sign-off, independence value, or participant decision. | Test |
| FR-110-AC-4 | A review can record participants with different explicit decisions without changing the reviewer's authored overall decision. | Test |

## Dependencies

- **Upstream**: [FR-001](./FR-001-safety-object-types.md), [FR-002](./FR-002-emitted-json-schemas.md), [FR-003](./FR-003-semantic-manifest-contract.md)
- **Downstream**: Dossier's PLAT-2374 source-record documents and design history file index.
