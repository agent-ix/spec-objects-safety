---
id: USE-SCENARIO-001
title: "RoutineTask"
type: use_scenario
object: use_scenario
---
# [USE-SCENARIO-001] RoutineTask

## Description

A person completes a routine task using the system under ordinary operating
conditions.

## Scenario

| User goal | Intended actions | Conditions |
|---|---|---|
| Complete a routine task | Follow the stated steps and confirm the result | Ordinary operating conditions |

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
| related_hazard | references | HAZ-001 | 1..1 |
