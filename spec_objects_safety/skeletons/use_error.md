---
id: USE-ERROR-001
title: "ActionOmitted"
type: use_error
object: use_error
---
<!-- use_error authoring skeleton. State an erroneous action or omission and
     its consequence. Reference the use_scenario, hazard and control that the
     authored record connects. -->
# [USE-ERROR-001] ActionOmitted

## Description

Describe the action or omission and its stated consequence.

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
