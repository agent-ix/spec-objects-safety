---
id: RELEASE-ROLES-001
title: "BrakeControllerReleaseRoles"
type: release_roles
object: release_roles
relationships:
  - target: INDEPENDENCE-POLICY-001
    type: references
---
# [RELEASE-ROLES-001] BrakeControllerReleaseRoles

## Release

| Product | Release |
| --- | --- |
| Brake controller | 2.4.0 |

## Items

| Item | Level |
| --- | --- |
| brake-logic | high |
| event-log | basic |

## People

| Person | Identity | Organisation | Unit | Reports to |
| --- | --- | --- | --- | --- |
| Ada Example | ada@example.org | Example Rail | Software | Dee Example |
| Ben Example | ben@example.org | Example Rail | Software | Dee Example |
| Cem Example | cem@example.org | Example Rail | Verification | Eva Example |
| Dee Example | dee@example.org | Example Rail | Software | none |
| Eva Example | eva@example.org | Example Rail | Verification | none |
| Fay Example | fay@example.net | Example Assessors | Rail | none |
| Fay Example | fay@example.net | Example Assessors | Rail | none |
| Gus Example | unknown | unknown | unknown | unknown |

## Roles

| Item | Role | Person | Approval |
| --- | --- | --- | --- |
| brake-logic | designer | Ada Example | none |
| brake-logic | tester | Ben Example | none |
| brake-logic | verifier | Cem Example | CAR-101 |
| brake-logic | validator | Eva Example | CAR-102 |
| brake-logic | assessor | Fay Example | CAR-103 |
| event-log | designer | Ben Example | none |
| event-log | tester | Ada Example | none |
| event-log | verifier | Cem Example | CAR-104 |
| event-log | validator | Eva Example | none |
| event-log | assessor | unknown | none |

## Properties

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| record_id | UUID | 1..1 | identity |

## Invariants

### RecordStatesNoIndependence

```filament
not present(self.independent)
```
