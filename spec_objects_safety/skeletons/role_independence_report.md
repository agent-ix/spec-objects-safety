---
id: ROLE-INDEPENDENCE-REPORT-001
title: "Example Role Independence Report"
type: role_independence_report
object: role_independence_report
outcome: met
release_roles:
  record: RELEASE-ROLES-001
  path: spec/RELEASE-ROLES-001.md
  sha256: 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef
independence_policy:
  record: INDEPENDENCE-POLICY-001
  path: spec/INDEPENDENCE-POLICY-001.md
  sha256: abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789
input_json: '{"release_roles":{},"independence_policy":{},"approval_trails":[]}'
report_json: '{"outcome":"met","items":[]}'
relations:
  - target: RELEASE-ROLES-001
    type: references
  - target: INDEPENDENCE-POLICY-001
    type: references
relationships:
  - target: RELEASE-ROLES-001
    type: references
  - target: INDEPENDENCE-POLICY-001
    type: references
---
<!-- Generated record example only. Quoin writes an accepted record only when
     the actual release report outcome is met. Do not use this example as
     evidence. Replace every value with output from quoin role-independence. -->
# [ROLE-INDEPENDENCE-REPORT-001] Example Role Independence Report

## Properties

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| record_id | UUID | 1..1 | identity |
