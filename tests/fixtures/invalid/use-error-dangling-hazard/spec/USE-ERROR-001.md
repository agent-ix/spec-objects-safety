---
id: USE-ERROR-001
title: "ActionOmitted"
type: use_error
object: use_error
---
# [USE-ERROR-001] ActionOmitted

## Description

A person omits a confirmation action, leaving the task in an unintended state.

## Error

| Action or omission | Consequence |
|---|---|
| Omit the confirmation action | The task remains in an unintended state |

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| use_error_id | UUID | 1..1 | identity |
| action_or_omission | String | 1..1 | minLength: 1 |
| consequence | String | 1..1 | minLength: 1 |

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| scenario | references | USE-SCENARIO-001 | 1..1 |
| missing_hazard | references | MISSING-HAZARD-001 | 1..1 |
| addressing_control | references | CTRL-001 | 1..1 |
