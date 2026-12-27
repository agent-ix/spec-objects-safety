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

- Two values SHALL be equal if they differ only in case, spaces, Unicode composition or
  invisible characters.
- Two values SHALL be alike if they are not equal and have the same letters and digits in the
  same order, without regard to accents. `Example Rail`, `Example-Rail` and `Example Rail.` are alike.
  A vowel sign that is written as a mark is a letter and not an accent, so `सीमा` and `सोम` differ.
  A mark that writers often leave out or swap is not a letter: the Hebrew points and accents
  (U+0591 to U+05C7), the Arabic vowel and hamza marks (U+0610 to U+061A, U+064B to U+065F, U+0670
  and U+06D6 to U+06ED) and the Devanagari nasal signs (U+0901 and U+0902). So `أحمد` and `احمد`
  are alike.
  A common second spelling is not a difference of letters either. The comparison SHALL read `ø` as
  `o`, `ł` as `l`, `đ` and `ð` as `d`, `ħ` as `h`, `ŧ` as `t`, `ß` as `ss`, `æ` as `ae`, `œ` as `oe`,
  `þ` as `th`, `ı` as `i`, `ى` and `ی` as `ي`, `ک` as `ك`, and `ة` and `ہ` as `ه`. It SHALL leave out
  `ء`, U+0640 and U+02B9 to U+02C1, and then read `ae`, `oe`, `ue` and `aa` as `a`, `o`, `u` and `a`.
  So `Müller` and `Mueller` are alike.
- An identity, an organisation or a unit SHALL be not known if it is `unknown`, `none`,
  `n/a`, `tbd`, `tbc`, `not known` or `not applicable`, in any case and punctuation, or has
  no letter and no digit.
- A person whose name is `unknown`, `none`, `n/a`, `tbd`, `tbc`, `not known` or `not applicable`,
  in any case and punctuation, or has no letter and no digit, SHALL be nobody, even with a row in
  the People table.
- Two names SHALL be the same person if the names are equal, or if both identities are
  known and equal.
- Rows of the People table SHALL be linked if their names or their identities are equal or
  alike, or if each is linked to a third row.
- Two different names SHALL be different people only if both identities are known and differ,
  and their rows are not linked.
- Otherwise the report SHALL say that the identity is missing, or that the spelling is unclear.
- Linked rows SHALL agree on organisation, unit and manager. If they do not, every item SHALL have a finding that names the rows, and
  a rule that needs the organisation, unit or manager of that person SHALL be `missing`.

### Rules

- A holder of a role that the policy requires at the level of the item SHALL have a known
  identity, whether or not a rule names the role. If not, then the report SHALL give
  `identity_unknown`.
- An item at a level at which no required role and no rule applies SHALL NOT be `met`.
- A rule SHALL be checked between each holder of one role and each holder of the other for the item.
- A rule SHALL be `not_met` if one pair of holders breaks it, `missing` if no pair breaks
  it and a fact that it needs is not known, and `met` otherwise.
- `reporting_line` SHALL follow `Reports to` from the holder of `Role` to `none`. If the
  chain meets a person who is not in the People table, `unknown`, or itself again, before
  it meets the other holder, then the fact is not known.
- `organisational_unit` SHALL compare the units only within one organisation. If the
  organisations or the units are alike, and nothing else separates the two people, then the
  spelling is unclear and the rule SHALL NOT be `met`.
- The report SHALL list every rule that applies to an item, with its result and its sources.

### Findings

| Finding | Kind | When |
|---|---|---|
| `same_person` | not met | One person holds both roles. |
| `reports_to_other_role` | not met | The holder of the first role reports to the holder of the second. |
| `same_organisational_unit` | not met | Both holders belong to one unit. |
| `level_without_rules` | missing | The policy does not list the level of the item, or none of its rows applies at that level. |
| `role_missing` | missing | A role that the policy requires, or that a rule names, has no holder. |
| `role_without_rules` | missing | No row of the policy, at any level, names the role of a holder. |
| `person_unknown` | missing | The holder is `unknown` or is not in the People table. |
| `identity_unknown` | missing | A rule, an approval or a required role needs an identity that is `unknown`. |
| `person_contradicted` | missing | Linked rows give different organisations, units or managers. |
| `spelling_unclear` | missing | A rule needs to tell apart two people whose rows are linked, or two organisations or units that are alike, or an approval depends on an entry whose approver cannot be told apart from the holder. |
| `organisation_unknown` | missing | A rule needs an organisation or a unit that is `unknown`. |
| `reporting_line_unknown` | missing | A rule needs a chain of managers that is not known to its end. |
| `approval_missing` | missing | The policy requires an approval and the role names none. |
| `approval_trail_missing` | missing | No trail was supplied for the approval record that a role names. |
| `approval_trail_incomplete` | missing | Engineering Assurance reports the trail as not complete. |
| `approval_not_verified` | missing | The trail has no entry of status `approved` by the holder. |
| `approval_not_standing` | missing | The latest `approved` entry by the holder does not state only meanings that the policy lists. |

- Each finding SHALL name the item, the role or roles, and the people it is about, and
  SHALL carry one sentence for a reader.
- An approval that a role names SHALL be checked whether or not the policy requires one.
- For a holder with an approval, the report SHALL give the record id, the record digest,
  and the tag, claimed time and meaning of each `approved` entry by that person. An
  `accepted` entry is not an approval.
- Engineering Assurance gives a withdrawal or a refusal the status `approved` too, with
  another meaning. An approval therefore SHALL stand only if the latest `approved` entry by
  the holder has a meaning and each of its meanings is in the `Approval meanings` of the policy.
- The latest entry SHALL be the one with the latest `claimed_at`. An entry that has the same
  time, or none, could be the latest too, so the approval SHALL stand only if each of them
  passes. An entry by somebody else does not change the approval of the holder.
- An entry whose approver is alike to the identity of the holder, or is equal or alike to the
  identity of a row linked to the row of the holder, is no approval by the holder unless it is
  equal to the identity of the holder. If the approval would not stand with such entries counted,
  then the report SHALL give `spelling_unclear`.
- An item SHALL be `not_met` if a rule or a finding of it is of that kind. Otherwise it SHALL
  be `missing` if a rule or a finding is of that kind, and `met` if it has no finding and each
  rule is met. The result of the release SHALL be
  found from its items in the same way.
- The report SHALL carry the basis and the sources of the policy.
- Identical inputs SHALL give identical reports.

### Refusals

- The crate SHALL give an error, and no report, for: a policy or a record that lists a
  value twice; a `From level` that is not a listed level; a source that is not listed; a
  rule between a role and itself; a policy without a level or without an approval meaning, or a record without an item; a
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
| FR-503-AC-6 | A role without a holder, an `unknown` person and a person who is not listed give `role_missing` or `person_unknown`, and each rule that names the role is `missing`. A holder whose name is one of the words for not known is nobody, and a holder of a required role without a known identity gives `identity_unknown` also where no rule names the role. | Test |
| FR-503-AC-7 | An `unknown` identity, organisation, unit or manager gives its finding and a `missing` result, and a chain of managers that ends outside the table or repeats does so too. | Test |
| FR-503-AC-8 | A level that the policy does not list gives `level_without_rules` and a `missing` result. So does a listed level at which no row applies, whatever roles are recorded. | Test |
| FR-503-AC-9 | An approval by the holder in a complete trail is reported with record, digest, tag and meaning. No approval, no trail, an incomplete trail, and a trail approved only by somebody else or only `accepted` each give their finding. An approval followed by a withdrawal, a refusal, a second meaning that is not listed, and a withdrawal without an order each give `approval_not_standing`; an approval after a withdrawal stands. A withdrawal whose approver differs from the holder only in punctuation gives `spelling_unclear`, and an approval by such an approver does not count. The same holds for an approver with an identity of a row linked to the row of the holder. | Test |
| FR-503-AC-10 | Each refusal gives its error code and names the value. | Test |
| FR-503-AC-11 | Two runs over the same inputs give the same JSON, and the JSON has no member that states independence. | Test |
| FR-503-AC-12 | A role with two holders is checked for each of them. | Test |
| FR-503-AC-13 | Two rows of one identity, or with names that are alike, that differ in organisation, unit or manager give `person_contradicted`, for a holder and for a manager of a holder, and the rule that needs the fact is `missing`. | Test |
| FR-503-AC-14 | A holder of a role that no row of the policy names gives `role_without_rules`; a role that the policy names only from a higher level gives none. | Test |
| FR-503-AC-15 | Organisations that differ in Unicode composition or in an invisible character are equal. Organisations, units, identities or names of people that differ only in punctuation, spaces between letters or accents give `spelling_unclear`. No such pair gives `met`, also when a third row links the two people. Values that differ in a vowel sign that is written as a mark are not alike; values that differ only in an accent are. Values that differ only in a Hebrew point, an Arabic vowel or hamza mark, or a Devanagari nasal sign are alike. Values that differ only by one of the second spellings listed above are alike. | Test |
| FR-503-AC-16 | `none`, `n/a` and a dash as identity, organisation or unit give the same finding as `unknown`. | Test |
| FR-503-AC-17 | A typed `role_independence_report` record contains the semantic inputs and approval trails used for its `met` report, references exactly the validated release_roles and independence_policy records, and records their SHA-256 digests. A consumer can reproduce the report from those inputs. The record type cannot represent `missing` or `not_met` as accepted evidence. | Test |

## Dependencies

- **Upstream**: [FR-501](./FR-501-release-roles-record.md), [FR-502](./FR-502-independence-policy.md); engineering-assurance FR-043; quire-rs FR-081 (record sections).
- **Downstream**: a command and a document that present the report belong to the consumers of the crate.
