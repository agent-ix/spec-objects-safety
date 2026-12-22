---
id: USE-SCENARIO-001
title: "RoutineTask"
type: use_scenario
object: use_scenario
---
<!-- use_scenario authoring skeleton. State the interaction goal, actions and
     conditions as authored by the people who know the use context. Add a
     references relationship to each hazard this scenario concerns. -->
# [USE-SCENARIO-001] RoutineTask

## Description

Describe the goal, intended actions, and conditions under which the interaction
is considered.

## Scenario

| User goal | Intended actions | Conditions |
|---|---|---|
| Complete a routine task | Follow the stated sequence | Ordinary operating conditions |

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| scenario_id | UUID | 1..1 | identity |
| user_goal | String | 1..1 | minLength: 1 |
| intended_actions | String | 1..1 | minLength: 1 |
| use_conditions | String | 1..1 | minLength: 1 |

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
