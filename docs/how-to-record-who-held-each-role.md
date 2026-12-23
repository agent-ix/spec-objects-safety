---
type: how-to
---

# How to record who held each role in a release

Record who designed, tested, verified, validated and assessed each item of a
release, and state how separate those roles must be. The role independence
report then names each rule that is not met and each fact that is missing.

## Prerequisites

- Quire, and this module with the modules it depends on.
- The integrity level that your project assigned to each item.
- The ids of the approval records that your people signed with Engineering
  Assurance, if they signed any.

Follow these steps:

1. Choose the rules.
2. Write the roles record.
3. Check both documents.
4. Read the report.

## Choose the rules

For rail software, copy `policies/rail-software-independence.md` from the npm
package `@agent-ix/spec-objects-safety` into your repository, for example as
`spec/safety/INDEPENDENCE-POLICY-001.md`, and give it that id.

The table is built from free public descriptions, which it lists. It is a
starting point and no substitute for the standard. Compare it with the edition
you follow, read its `Limits` section, and change its rows as you agree with
your assessor. The report follows your copy.

To add a rule, add a row to `Separations`:

```markdown
| From level | Role | Separate from | Separation | Sources |
| --- | --- | --- | --- | --- |
| SIL 2 | verifier | validator | person | assessor-agreement |
```

A row applies at its level and at each level listed after it. So list `Levels` from the lowest to the
highest. In another order a level loses rows and can be `met` with fewer rules than you meant:
check that each item of the report lists at least the rules of the levels below its own. A level
at which no row applies is reported as `level_without_rules`. `Separation` is
one of:

| Value | The two roles |
| --- | --- |
| `person` | are held by different people |
| `reporting_line` | as `person`, and the first does not report to the second, directly or through others |
| `organisational_unit` | as `person`, and the people belong to different organisations or units |

Add `assessor-agreement` to `Sources` with the place where the agreement can be
read. A policy for another industry has the same form with other levels and roles.

## Write the roles record

Start from `skeletons/release_roles.md`. Write one document per release:

```markdown
## Items

| Item | Level |
| --- | --- |
| brake-logic | SIL 4 |

## People

| Person | Identity | Organisation | Unit | Reports to |
| --- | --- | --- | --- | --- |
| Ada Example | ada@example.org | Example Rail | Software | none |
| Cem Example | cem@example.org | Example Rail | Verification | unknown |

## Roles

| Item | Role | Person | Approval |
| --- | --- | --- | --- |
| brake-logic | implementer | Ada Example | none |
| brake-logic | verifier | Cem Example | CAR-101 |
```

- `Identity` is the name the person signs with. Engineering Assurance gives it as
  `approver` in an approval trail.
- `Reports to` is a person of the same table, or `none`. List the managers too.
- `Approval` is the id of the approval record. Do not copy the approver, the
  date or the signature: the report reads them from the approval trail.
- Write `unknown` for what you do not know. A holder called `unknown`, `TBD`, `n/a` or `-` is nobody.
  A holder of a required role needs a known identity, also where no rule names the role. `none` means something only in `Reports to` and
  `Approval`. In the other columns the report reads it as not known.
- Give a role the name that your policy uses. A role that the policy does not name is
  reported as `role_without_rules`.
- Spell a person, an organisation, a unit and an identity the same way in each row. Values that differ
  only in punctuation, spaces, accents or a common second spelling,
  such as `Müller` and `Mueller`, are reported as `spelling_unclear`, never as different.
- If one person has two rows, give both the same identity, organisation, unit and manager.
- If two people have almost the same name, add something that tells them apart, such as the
  unit: `Jo Ann Lee (Test)`.

Several people can hold one role: give each a row. An item can be one component,
so that a developer can test what somebody else developed.

## Check both documents

```sh
quire validate --okf --module <module directories> --repo <org>/<repo>=.
```

Quire refuses an empty cell, an item or person listed twice, and an unknown
`Separation` or `Approval` value.

## Read the report

No command produces the report. Until a command produces the report, you need a program to
produce it.

The crate `agent-ix-role-independence` compares the two records and the approval
trails. Each item has one of three results:

| Result | Meaning |
| --- | --- |
| `met` | The recorded facts meet each rule of your policy. |
| `not_met` | A rule is broken, for example by an author who verified their own work. |
| `missing` | No rule is known to be broken, and a role, a person or a fact is not known. |

Make each approval trail with `engineering-assurance approval-trail`, and give the
request its receipt context (`tag_receipts`). Without it Engineering Assurance cannot
notice a deleted tag, such as a withdrawal, and reports the trail as not complete. The
report then shows the approval and also `approval_trail_incomplete`.

Engineering Assurance lists a withdrawal or a refusal as a signed entry too, with another
meaning. An approval stands only if the latest entry of the holder states a meaning from the
`Approval meanings` of your policy, and nothing else. List the words that your people sign
there, exactly as they sign them. Otherwise the report says `approval_not_standing`.

`met` is a statement about your policy and your record. It does not say that a
person is independent or that a standard is satisfied. The report cannot see
that two names of one organisation, such as a short and a full one, or two identities
of one person, belong together.

## Result

You have one record per release that says who held each role, and a report that
names what your assessor will ask about.
