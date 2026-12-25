---
id: FR-012
title: "A rejected, expired or not-yet-valid control mitigates nothing"
type: FR
relationships:
  - target: "ix://agent-ix/spec-objects-safety/StR-001"
    type: "satisfies"
  - target: "ix://agent-ix/spec-objects-safety/FR-008"
    type: "depends_on"
  - target: "ix://agent-ix/spec-objects-safety/FR-204"
    type: "depends_on"
  - target: "ix://agent-ix/quire-rs/FR-105"
    type: "depends_on"
---
# FR-012: A rejected, expired or not-yet-valid control mitigates nothing

## Description

A `mitigates` or `assumes` edge alone does not show that a control is there, because the edge stays when the control is
rejected, has ended or has not started. The module SHALL count a control only while it is in force. The module states this
with the `to_require` endpoint tests of quire-rs FR-105.

## Inputs

- `control` documents and their frontmatter `status` and `validity_interval`, and the `mitigates` and `assumes`
  relationships that join them to `hazard`, `failure_mode` and `risk_estimate` documents.

## Outputs

- The findings `unmitigated-hazard`, `unmitigated-failure-mode` and `post-control-without-control`.

## Behavior

- `hazard-has-mitigation`, `failure-mode-has-mitigation` and `post-control-assumes-control` SHALL each require of the far
  end the two tests `{field: status, none_of: [rejected]}` and `{field: validity_interval, in_effect: true}`.
- A control with `status: rejected` SHALL NOT count, however the word is capitalised. A control that states no `status`,
  or another one, SHALL count, subject to its validity.
- A control SHALL count only when its `validity_interval` covers the whole evaluation date, as quire-rs FR-105 reads it.
  A control with no `validity_interval` SHALL count.
- A finding SHALL name each control that was left out, with the field and the reason.
- One control in force is enough: a control that is left out beside it raises none of these findings.
- A `mitigates` edge written by a document of another type passes the same two tests on that document's frontmatter.
- The `control-without-*` checks of [FR-302](./FR-302-risk-control-implemented-and-verified.md) report on the control
  itself and SHALL apply whether or not it is in force.
- The rules need a Quire with quire-rs FR-105. An older one does not load the module.
- The manifest SHALL require the Security module in `depends_on`, as `spec-objects-security` at `^0.3.0`, the lowest
  version range whose `control` can declare `status` and `validity_interval`. The range is matched against the manifest
  `version` field. A module version does not identify the two
  fields: some 0.3.0 builds declare no `validity_interval`. `quire validate` does not read `depends_on`;
  `quire relations --module` refuses when no Security module matches it.
- With no Security module, or with release 0.20.0 or earlier, validation SHALL fail: Quire drops
  `hazard-has-mitigation` and `failure-mode-has-mitigation` and reports `declared-model-dropped` as an error for each.
  Quire drops them because the only `status` with an `enum` is then that of a `tension`, which lacks `rejected`. The
  `tension` states stay the three of [FR-401](./FR-401-tension-object-type.md): a conflict is never `rejected`, and a
  fourth state would pass both tension completeness rules.
- Under `quire validate`, release 0.30.0, which declares neither field on a `control`, still loads both checks. They
  read the frontmatter of the control document: a `class_reclassification` there has a `status` with `rejected` in its
  `enum`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-012-AC-1 | A hazard, a failure mode and a post-control estimate whose only control has `status: Rejected` raise `unmitigated-hazard`, `unmitigated-failure-mode` and `post-control-without-control`, each naming the control. | Test |
| FR-012-AC-2 | The same three findings are raised, each naming the control, when the only control's `validity_interval` has ended or has not started. | Test |
| FR-012-AC-3 | A control with no `status` or `status: approved`, and with no `validity_interval` or one that covers the evaluation date, raises none of the three findings. | Test |
| FR-012-AC-4 | A control in force beside a rejected one raises none of the three findings. | Test |
| FR-012-AC-5 | A hazard whose only mitigator is an NFR with `status: rejected` raises `unmitigated-hazard`, naming the NFR. | Test |
| FR-012-AC-7 | With no Security module, validating a corpus fails and reports `declared-model-dropped` for `hazard-has-mitigation` and for `failure-mode-has-mitigation`. | Test |

## Dependencies

- **Upstream**: [FR-008](./FR-008-mitigation-coverage-findings.md), [FR-204](./FR-204-post-control-risk-estimate.md);
  `agent-ix/quire-rs` FR-105; `agent-ix/spec-objects-security` FR-080 (the control's `status` and `validity_interval`)
