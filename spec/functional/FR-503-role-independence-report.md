---
id: FR-503
title: "The role independence report names each rule that is not met and each fact that is missing"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-safety/StR-501"
    type: "satisfies"
  - target: "ix://agent-ix/spec-objects-safety/FR-501"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-safety/FR-502"
    type: "depends_on"
  - target: "ix://agent-ix/engineering-assurance/FR-043"
    type: "depends_on"
---
# FR-503: The role independence report names each rule that is not met and each fact that is missing

## Description

The crate `agent-ix-role-independence` in `crates/role-independence/` SHALL compare one
`release_roles` record with one `independence_policy` record and the approval trails that
Engineering Assurance reported. It reads the records that `quire extract --semantic`
gives and the `engineering-assurance.approval-trail-result/v1` documents as they are. It
reads no file, starts no program and verifies no signature.

A rule is met only when the facts show it. Whatever is not known is reported as missing.
The report never states that a person is independent. It states which rules of the named
policy are met.

## Behavior

### Who is the same person

- Two names SHALL be the same person if the names are equal, or if both identities are
  known and equal. Case and repeated spaces make no difference.
- Two different names SHALL be different people only if both identities are known and differ.
- Otherwise the report SHALL say that the identity is missing.

### Rules

- A rule SHALL be checked between each holder of one role and each holder of the other for the item.
- A rule SHALL be `not_met` if one pair of holders breaks it, `missing` if no pair breaks
  it and a fact that it needs is not known, and `met` otherwise.
- `reporting_line` SHALL follow `Reports to` from the holder of `Role` to `none`. If the
  chain meets a person who is not in the People table, `unknown`, or itself again, before
  it meets the other holder, then the fact is not known.
- `organisational_unit` SHALL compare the units only within one organisation.
- The report SHALL list every rule that applies to an item, with its result and its sources.

### Findings

| Finding | Kind | When |
|---|---|---|
| `same_person` | not met | One person holds both roles. |
| `reports_to_other_role` | not met | The holder of the first role reports to the holder of the second. |
| `same_organisational_unit` | not met | Both holders belong to one unit. |
| `level_without_rules` | missing | The policy does not list the level of the item. |
| `role_missing` | missing | A role that the policy requires, or that a rule names, has no holder. |
| `person_unknown` | missing | The holder is `unknown` or is not in the People table. |
| `identity_unknown` | missing | A rule or an approval needs an identity that is `unknown`. |
| `organisation_unknown` | missing | A rule needs an organisation or a unit that is `unknown`. |
| `reporting_line_unknown` | missing | A rule needs a chain of managers that is not known to its end. |
| `approval_missing` | missing | The policy requires an approval and the role names none. |
| `approval_trail_missing` | missing | No trail was supplied for the approval record that a role names. |
| `approval_trail_incomplete` | missing | Engineering Assurance reports the trail as not complete. |
| `approval_not_verified` | missing | The trail has no entry of status `approved` by the holder. |

- Each finding SHALL name the item, the role or roles, and the people it is about, and
  SHALL carry one sentence for a reader.
- An approval that a role names SHALL be checked whether or not the policy requires one.
- For a holder with an approval, the report SHALL give the record id, the record digest,
  and the tag and meaning of each `approved` entry by that person. It SHALL NOT interpret a
  meaning. An `accepted` entry is not an approval.
- An item SHALL be `not_met` if it has a finding of that kind, `missing` if it has only
  findings of the other kind, and `met` if it has none. The result of the release SHALL be
  found from its items in the same way.
- The report SHALL carry the basis and the sources of the policy.
- Identical inputs SHALL give identical reports.

### Refusals

- The crate SHALL give an error, and no report, for: a policy or a record that lists a
  value twice; a `From level` that is not a listed level; a source that is not listed; a
  rule between a role and itself; a policy without a level, or a record without an item; a
  role of an item that is not listed; a trail of another protocol; and two trails for one
  record. The error SHALL carry a stable code and name the value.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-503-AC-1 | For a release that meets the shipped policy at each level, the report is `met`, has no finding, and lists each rule that applies with its sources. | Test |
| FR-503-AC-2 | An implementer who verified the same item gives `same_person`, naming the item, both roles and the person, and the same person as verifier of another item gives none. | Test |
| FR-503-AC-3 | One person listed under two names with one identity gives `same_person`. | Test |
| FR-503-AC-4 | A validator who reports to the project manager through another person gives `reports_to_other_role` from the level where the policy asks for it, and not below. | Test |
| FR-503-AC-5 | An assessor in the unit of the implementer gives `same_organisational_unit`; one in another unit or organisation does not. | Test |
| FR-503-AC-6 | A role without a holder, an `unknown` person and a person who is not listed give `role_missing` or `person_unknown`, and each rule that names the role is `missing`. | Test |
| FR-503-AC-7 | An `unknown` identity, organisation, unit or manager gives its finding and a `missing` result, and a chain of managers that ends outside the table or repeats does so too. | Test |
| FR-503-AC-8 | A level that the policy does not list gives `level_without_rules` and a `missing` result. | Test |
| FR-503-AC-9 | An approval by the holder in a complete trail is reported with record, digest, tag and meaning. No approval, no trail, an incomplete trail, and a trail approved only by somebody else or only `accepted` each give their finding. | Test |
| FR-503-AC-10 | Each refusal gives its error code and names the value. | Test |
| FR-503-AC-11 | Two runs over the same inputs give the same JSON, and the JSON has no member that states independence. | Test |
| FR-503-AC-12 | A role with two holders is checked for each of them. | Test |

## Dependencies

- **Upstream**: [FR-501](./FR-501-release-roles-record.md), [FR-502](./FR-502-independence-policy.md); engineering-assurance FR-043; quire-rs FR-081 (record sections).
- **Downstream**: a command and a document that present the report belong to the consumers of the crate.
