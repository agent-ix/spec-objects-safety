---
id: FR-502
title: "An independence policy is a table of rules that a project can change, and the module ships one for rail software"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-safety/StR-501"
    type: "satisfies"
  - target: "ix://agent-ix/spec-objects-safety/FR-004"
    type: "depends_on"
---
# FR-502: An independence policy is a table of rules that a project can change, and the module ships one for rail software

## Description

The module SHALL declare an `independence_policy` object type: the levels, the roles that
must be recorded from each level, the signed meanings that count as an approval, and the
pairs of roles that must be separate from each level. The rules are data in the document. No tool holds a rule, a role name or a level
name of its own, so a customer or an assessor changes the rules by changing the document.

The module ships one policy, `policies/rail-software-independence.md`. It is built only
from public descriptions that anyone can read free of charge, and it says so. It contains
no text or title of a standard and is no substitute for one. A project copies it, compares
it with the edition it follows, and changes it as agreed with its assessor.

### Separations

| Separation | Meaning |
|---|---|
| `person` | The two roles are held by different people. |
| `reporting_line` | As `person`, and the holder of `Role` does not report to the holder of `Separate from`, directly or through others. |
| `organisational_unit` | As `person`, and the two people belong to different organisations or to different units of one organisation. |

## Behavior

- The type SHALL require these sections. Each is one table with exactly these columns.

  | Section | Columns | Rows |
  |---|---|---|
  | Basis | `Statement` | exactly one |
  | Levels | `Level` | one per level, the least demanding first |
  | Required roles | `From level`, `Role`, `Approval` | one per role |
  | Approval meanings | `Meaning` | one per meaning that counts as an approval |
  | Separations | `From level`, `Role`, `Separate from`, `Separation`, `Sources` | one per rule |
  | Sources | `Source`, `Publisher`, `Address`, `Read on` | one per source |

- A row SHALL apply at its `From level` and at each level listed after it.
- `Approval` SHALL be exactly `required` or `not_required`. `Separation` SHALL be exactly
  one of the three values above. Neither SHALL have a default.
- A signed meaning that is not listed SHALL NOT count as an approval. The list holds what a
  signer states to approve. A withdrawal or a refusal needs no row.
- `Sources` SHALL name one or more entries of the Sources table, separated by commas.
- If a cell is empty or an unfilled placeholder, then validation SHALL fail naming the column.
- If a level, an approval meaning or a source is listed twice, then validation SHALL fail naming it.
- The npm package SHALL contain the shipped policy.
- Each separation of the shipped policy SHALL name a source that states it, and each
  source SHALL have an `https` address and the day on which it was read.
- The shipped policy SHALL state that its rules come from free public descriptions, that
  no standard was read for it, which exceptions the sources mention and it leaves out,
  and which of its values no source states.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-502-AC-1 | The skeleton and the shipped policy each validate, and Quire extracts their levels in order, required roles, approval meanings, separations and sources. | Test |
| FR-502-AC-2 | A separation outside the three values, an approval outside the two values, an empty source cell, a second row for one level and a second row for one approval meaning each fail validation naming the column or the value. | Test |
| FR-502-AC-3 | Changing one row of the shipped document changes the report of FR-503 for the same release, with no change of code. | Test |
| FR-502-AC-4 | The basis of the shipped policy says that the rules come from free public descriptions and that no standard was read, each separation names a listed source, and each source has an `https` address and a day. | Test |
| FR-502-AC-5 | The npm package contains the shipped policy. | Test |

## Dependencies

- **Upstream**: [FR-004](./FR-004-type-distinct-safety-schemas.md)
- **Downstream**: [FR-501](./FR-501-release-roles-record.md), [FR-503](./FR-503-role-independence-report.md)
