---
id: INDEPENDENCE-POLICY-001
title: "ProjectIndependencePolicy"
type: independence_policy
object: independence_policy
---
<!-- independence_policy authoring template (spec-objects-safety). FICTIONAL
     EXAMPLE ONLY: replace every row. For rail software start from
     `policies/rail-software-independence.md` in this package. Contract:
     - "## Basis": one row that says where the rules come from.
     - "## Levels": one row per level, the least demanding first.
     - "## Required roles": the roles that must be recorded. `Approval` is
       `required` or `not_required`.
     - "## Approval meanings": what a signer states to approve. Any other signed
       meaning, such as a withdrawal, does not count.
     - "## Separations": `Separation` is `person`, `reporting_line` (the holder
       of `Role` does not report to the holder of `Separate from`) or
       `organisational_unit`. `Sources` lists names from "## Sources".
     - A row applies at its `From level` and at each level listed after it.
     - "## Sources": where each rule can be read. -->
# [INDEPENDENCE-POLICY-001] ProjectIndependencePolicy

## Basis

| Statement |
| --- |
| Example only; say where your rules come from and who agreed to them. |

## Levels

| Level |
| --- |
| example-basic |
| example-high |

## Required roles

| From level | Role | Approval |
| --- | --- | --- |
| example-basic | designer | not_required |
| example-basic | verifier | required |

## Approval meanings

| Meaning |
| --- |
| approved |

## Separations

| From level | Role | Separate from | Separation | Sources |
| --- | --- | --- | --- | --- |
| example-high | verifier | designer | person | example |

## Sources

| Source | Publisher | Address | Read on |
| --- | --- | --- | --- |
| example | Example publisher; replace | https://example.org/roles | 2026-01-01 |

## Properties

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| policy_id | UUID | 1..1 | identity |
