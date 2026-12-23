---
id: INDEPENDENCE-POLICY-001
title: "ExampleIndependencePolicy"
type: independence_policy
object: independence_policy
---
# [INDEPENDENCE-POLICY-001] ExampleIndependencePolicy

## Basis

| Statement |
| --- |
| Made up for a test. |

## Levels

| Level |
| --- |
| basic |
| high |

## Required roles

| From level | Role | Approval |
| --- | --- | --- |
| basic | designer | not_required |
| basic | tester | not_required |
| basic | verifier | required |
| high | validator | required |
| high | assessor | required |

## Approval meanings

| Meaning |
| --- |
| approved |
| approved |
| verification is complete |

## Separations

| From level | Role | Separate from | Separation | Sources |
| --- | --- | --- | --- | --- |
| basic | verifier | designer | person | example |
| high | validator | designer | reporting_line | example, other |
| high | assessor | designer | organisational_unit | example |

## Sources

| Source | Publisher | Address | Read on |
| --- | --- | --- | --- |
| example | Example publisher | https://example.org/roles | 2026-12-22 |
| other | Other publisher | https://example.org/other | 2026-12-22 |

## Properties

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| policy_id | UUID | 1..1 | identity |

## Invariants

### PolicyCarriesNoScore

```filament
not present(self.score)
```
