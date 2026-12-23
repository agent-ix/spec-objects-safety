---
id: RAIL-SOFTWARE-INDEPENDENCE
title: "RailSoftwareIndependence"
type: independence_policy
object: independence_policy
---
# [RAIL-SOFTWARE-INDEPENDENCE] RailSoftwareIndependence

A starting table for software in rail signalling, control, protection and rolling stock.
Copy it into your project, compare it with the edition of the standard that you follow,
and change it as you agree with your assessor. The tool follows your copy.

## Basis

| Statement |
| --- |
| These rules come only from the free public descriptions listed under Sources. No standard was read for them. They are incomplete and are no substitute for the standard or for the judgement of an assessor. |

## Levels

SIL 0 is also called basic integrity.

| Level |
| --- |
| SIL 0 |
| SIL 1 |
| SIL 2 |
| SIL 3 |
| SIL 4 |

## Required roles

| From level | Role | Approval |
| --- | --- | --- |
| SIL 0 | requirements_manager | not_required |
| SIL 0 | designer | not_required |
| SIL 0 | implementer | not_required |
| SIL 0 | tester | not_required |
| SIL 0 | verifier | required |
| SIL 0 | validator | required |
| SIL 1 | project_manager | not_required |
| SIL 1 | assessor | required |

## Approval meanings

An approval counts only if the latest signed entry of the person states one of these
meanings. Add the ones that your people sign. A withdrawal or a refusal needs no row.

| Meaning |
| --- |
| approved |

## Separations

A row applies at its level and at each higher level.

| From level | Role | Separate from | Separation | Sources |
| --- | --- | --- | --- | --- |
| SIL 0 | verifier | requirements_manager | person | kealu |
| SIL 0 | verifier | designer | person | kealu |
| SIL 0 | verifier | implementer | person | kealu, wikipedia |
| SIL 0 | validator | requirements_manager | person | kealu |
| SIL 0 | validator | designer | person | kealu |
| SIL 0 | validator | implementer | person | kealu, csa |
| SIL 1 | tester | requirements_manager | person | csa |
| SIL 1 | tester | designer | person | csa |
| SIL 1 | tester | implementer | person | csa, kealu |
| SIL 1 | verifier | tester | person | csa |
| SIL 1 | validator | tester | person | csa |
| SIL 1 | assessor | project_manager | organisational_unit | csa, kealu |
| SIL 1 | assessor | requirements_manager | organisational_unit | csa, kealu |
| SIL 1 | assessor | designer | organisational_unit | csa, kealu |
| SIL 1 | assessor | implementer | organisational_unit | csa, kealu |
| SIL 1 | assessor | tester | organisational_unit | csa, kealu |
| SIL 1 | assessor | verifier | organisational_unit | csa, kealu |
| SIL 1 | assessor | validator | organisational_unit | csa, kealu |
| SIL 3 | verifier | validator | person | csa |
| SIL 3 | validator | project_manager | reporting_line | csa, kealu, heicon |

## Sources

| Source | Publisher | Address | Read on |
| --- | --- | --- | --- |
| csa | CSA Engineering, article on project organisation | https://www.csa.ch/en/blog/the-new-en-50716-rules-for-project-organisation | 2026-12-22 |
| kealu | Kealu, article on independent verification and validation | https://www.kealu.com/blog/independent-verification-and-validation-agentic-work | 2026-12-22 |
| heicon | HEICON, article on rail software | https://heicon-ulm.de/en/en-50128-functional-safety-in-the-railway-industry/ | 2026-12-22 |
| wikipedia | Wikipedia, section on independence | https://en.wikipedia.org/wiki/Software_system_safety | 2026-12-22 |

## Limits

These exceptions and differences are in the public descriptions and not in the table:

- From SIL 1, a verifier or validator who tests is accepted if a second verifier or validator reviews the tests (csa).
- At SIL 3 and SIL 4, a validator who also verifies is accepted if another validator reviews that work (csa).
- A developer may test a component that somebody else developed (csa). List each component as an item of its own to show this.
- Older descriptions also name an integrator. Add the role and its rules if your edition has it.

No source states these values. They are choices of this table:

- the `Approval` column: a signed approval is asked from the verifier, the validator and the assessor;
- the list of approval meanings;
- a rule that says "the project team" is written as one row per role;
- the project manager is recorded from SIL 1, because the rule on the assessor needs it.

## Properties

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| policy_id | UUID | 1..1 | identity |
