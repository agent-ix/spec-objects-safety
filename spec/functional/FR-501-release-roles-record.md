---
id: FR-501
title: "A release roles record states who held each role for each item of a release"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-safety/StR-501"
    type: "satisfies"
  - target: "ix://agent-ix/spec-objects-safety/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-safety/FR-502"
    type: "depends_on"
  - target: "ix://agent-ix/engineering-assurance/FR-043"
    type: "depends_on"
---
# FR-501: A release roles record states who held each role for each item of a release

## Description

The module SHALL declare a `release_roles` object type. One document covers one release
of one product. It lists the items, the people, and who held which role for which item.

The record states facts that a person enters. It holds no statement that somebody was
independent: [FR-503](./FR-503-role-independence-report.md) finds that out from the
facts. The level of an item is the one the project assigned. Nothing here derives it.

An approval stays where it is. A role names the Engineering Assurance approval record by
its record id, and the record copies no approver, date, meaning or signature.

`design_review` ([FR-110](./FR-110-development-and-design-records.md)) has an
`Independent` column that a person fills with `yes` or `no` for one review. It is not
read here.

## Behavior

- The type SHALL require these sections. Each is one table with exactly these columns.

  | Section | Columns | Rows |
  |---|---|---|
  | Release | `Product`, `Release` | exactly one |
  | Items | `Item`, `Level` | one per item |
  | People | `Person`, `Identity`, `Organisation`, `Unit`, `Reports to` | one per person |
  | Roles | `Item`, `Role`, `Person`, `Approval` | one per holder of a role |

- `Identity` SHALL be the name under which the person signs, as the `approver` member of
  an Engineering Assurance approval trail gives it.
- `Reports to` SHALL be the name of a person, or `none` for a person who reports to nobody.
- `Approval` SHALL be the id of the approval record that the person signed for the role, or `none`.
- An author SHALL write `unknown` in `Identity`, `Organisation`, `Unit`, `Reports to` or
  the `Person` of a role for a fact that is not known.
- `none` has a meaning only in `Reports to` and `Approval`. In `Identity`, `Organisation`
  and `Unit` it states no fact, and FR-503 reads it like `unknown`.
- The rows of one identity SHOULD agree on organisation, unit and manager. FR-503 reports
  rows that do not.
- If a cell is empty or an unfilled placeholder, then validation SHALL fail naming the column.
- If an item or a person is listed twice, then validation SHALL fail naming it.
- Several people MAY hold one role for one item. Each has a row.
- The type SHALL allow a `references` edge to `independence_policy` documents and to nothing else.
- The record schema SHALL NOT declare a statement of independence, an approver, a date or a signature.
- The skeleton SHALL validate as shipped.
- The skeleton SHALL say that its values are fictional.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-501-AC-1 | A record with a designer, tester, verifier, validator and assessor for each of two items validates, and Quire extracts each item with its level, each person with identity, organisation, unit and manager, and each role with its item, person and approval record. | Test |
| FR-501-AC-2 | An empty organisation, a placeholder person, a second row for one item and a second row for one person each fail validation naming the column or the value. | Test |
| FR-501-AC-3 | A record with `unknown` for a person, an identity, an organisation, a unit and a manager validates. | Test |
| FR-501-AC-4 | A `references` edge to an `independence_policy` validates, and one to a `hazard` is refused. | Test |
| FR-501-AC-5 | The emitted schemas of the record declare no property for independence, an approver, a date, a signature or a meaning. | Test |

## Dependencies

- **Upstream**: [FR-004](./FR-004-type-distinct-safety-schemas.md), [FR-502](./FR-502-independence-policy.md); engineering-assurance FR-043 owns the approval trail.
- **Downstream**: [FR-503](./FR-503-role-independence-report.md)
