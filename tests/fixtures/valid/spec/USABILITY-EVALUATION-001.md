---
id: USABILITY-EVALUATION-001
title: "InteractionEvaluation"
type: usability_evaluation
object: usability_evaluation
---
# [USABILITY-EVALUATION-001] InteractionEvaluation

## Description

An observed evaluation records its scope and result without making a safety
decision.

## Evaluation

| Method | Evaluated at | Scope | Result |
|---|---|---|---|
| Observed task walkthrough | 2026-12-21T01:00:00+01:00 | Routine task | The author recorded the observed result |

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| evaluation_id | UUID | 1..1 | identity |
| method | String | 1..1 | minLength: 1 |
| evaluated_at | Timestamp | 1..1 | |
| scope | String | 1..1 | minLength: 1 |
| result | String | 1..1 | minLength: 1 |

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| examined_scenario | references | USE-SCENARIO-001 | 1..1 |
| observed_error | references | USE-ERROR-001 | 0..* |
