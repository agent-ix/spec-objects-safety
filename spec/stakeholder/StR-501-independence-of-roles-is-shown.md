---
id: StR-501
title: "The people who check software are shown to be independent of those who wrote it"
type: StR
---
# StR-501: The people who check software are shown to be independent of those who wrote it

## Stakeholder Need

A team that builds software to an integrity level **SHALL** record who held each role
for each item of a release, and **SHALL** be told where the independence that the level
asks for is not met or cannot be shown. Source: PLAT-2665.

## Rationale

Rail software is accepted partly on the independence of the people who verified,
validated and assessed it. An approval record says who signed. It does not say which
role the person held for the item, or whether the same person wrote it. How much
independence is enough depends on the integrity level, on the edition of the standard
that a project follows and on what its assessor agreed. That rule is therefore data that
a project can change, and not a constant in a tool.

## Validation Criteria

| ID | Criteria | Validation |
|----|----------|------------|
| StR-501-VC-1 | For one release, a person can see who held each role for each item, each rule that is not met, and each fact that is missing. | Demonstration |
