---
id: RELEASE-ROLES-001
title: "ProductReleaseRoles"
type: release_roles
object: release_roles
---
<!-- release_roles authoring template (spec-objects-safety). FICTIONAL EXAMPLE
     ONLY: nobody named here held a role. Replace every row. Contract:
     - "## Release": one row.
     - "## Items": one row per item, with the level your project assigned.
     - "## People": `Identity` is the name the person signs approvals with.
       `Reports to` is a person of this table, or `none`.
     - "## Roles": one row per holder. `Approval` is the id of the approval
       record the person signed, or `none`. Never copy the approval here.
     - Write `unknown` for what you do not know. The report then says it is
       missing.
     Link the policy your release follows:

       relationships:
         - target: INDEPENDENCE-POLICY-001
           type: references -->
# [RELEASE-ROLES-001] ProductReleaseRoles

## Release

| Product | Release |
| --- | --- |
| Example product; replace | 0.0.0 |

## Items

| Item | Level |
| --- | --- |
| example-item | example-high |

## People

| Person | Identity | Organisation | Unit | Reports to |
| --- | --- | --- | --- | --- |
| Example designer; replace | designer@example.org | Example organisation | Development | none |
| Example verifier; replace | unknown | Example organisation | Verification | none |

## Roles

| Item | Role | Person | Approval |
| --- | --- | --- | --- |
| example-item | designer | Example designer; replace | none |
| example-item | verifier | Example verifier; replace | none |

## Properties

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| record_id | UUID | 1..1 | identity |
