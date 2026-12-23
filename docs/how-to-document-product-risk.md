---
type: how-to
description: "Connect a product hazard to controls, estimates, and a human residual-risk decision."
---

# How to document product risk

Use the safety module to connect a hazard to a hazardous situation, harms, controls, risk estimates, and a person's residual-risk decision.

## Steps

1. Run `quoin module ensure-defaults`. Set `ISO_MODULE`, `SAFETY_MODULE`, and `SECURITY_MODULE` to the installed directories (`targetPath` in `quoin module list`) of `spec-artifacts-iso`, `spec-objects-safety`, and `spec-objects-security`. The security module defines the `control` type.

2. Start from the module skeletons and create one record for each concept:

```bash
mkdir -p spec/safety
cp "$SAFETY_MODULE/skeletons/hazard.md" spec/safety/HAZ-001.md
cp "$SAFETY_MODULE/skeletons/hazardous_situation.md" spec/safety/SIT-001.md
cp "$SAFETY_MODULE/skeletons/harm.md" spec/safety/HARM-001.md
cp "$SECURITY_MODULE/skeletons/control.md" spec/safety/CTRL-001.md
cp "$SAFETY_MODULE/skeletons/risk_estimate.md" spec/safety/EST-001.md
cp "$SAFETY_MODULE/skeletons/acceptability_policy.md" spec/safety/POL-001.md
cp "$SAFETY_MODULE/skeletons/residual_risk.md" spec/safety/RR-001.md
cp "$ISO_MODULE/skeletons/fr.md" spec/safety/FR-001.md
cp "$ISO_MODULE/skeletons/tc.md" spec/safety/TC-001.md
cp "$ISO_MODULE/skeletons/tc.md" spec/safety/TC-002.md
```

Replace the example content and every `<...>` placeholder with your product's content. Change the `id` in `TC-002.md` to `TC-002`. Write a hazard as a system state. Write a hazardous situation as the case where that state coincides with something that can be harmed. Put the severity and probability judgment on the estimate, with its author and date.

3. Connect the records with `relationships` in each document's frontmatter. The step 6 checks need these links:

| Document | Link type | Target |
|---|---|---|
| `SIT-001.md` | `arises_from` | `HAZ-001` |
| `HARM-001.md` | `arises_from` | `SIT-001` |
| `CTRL-001.md` | `mitigates` | `HAZ-001` |
| `EST-001.md` | `estimates` | `SIT-001` |
| `EST-001.md` | `assumes` | `CTRL-001` |
| `RR-001.md` | `estimate` | `EST-001` |
| `RR-001.md` | `references` | `POL-001` |
| `FR-001.md` | `satisfies` | `CTRL-001` |
| `TC-001.md` | `verifies_implementation` | `CTRL-001` |
| `TC-002.md` | `verifies_effectiveness` | `CTRL-001` |

Also set `phase: post_control` in the frontmatter of `EST-001.md`. An NFR can take the place of the FR, with the same `satisfies` link.

A verification done by inspection or analysis has no test. Record it in an `Inspections` document from `spec-artifacts-process`, which can author either verification link, or both, in place of a TC. Name in `Obligation` the acceptance criterion the act checked. For example, `spec/evidence/inspections.md`:

```markdown
---
id: INS-001
title: "Control inspection record"
type: Inspections
relationships:
  - target: ix://example/my-product/CTRL-001
    type: verifies_implementation
---
## Inspections

| ID | Obligation | Who | Commit | Verdict | Note |
|----|------------|-----|--------|---------|------|
| INSP-001 | FR-001-AC-1 | <name> | <commit> | Pass | <what was read> |
```

To validate it, set `PROCESS_MODULE` to the installed `spec-artifacts-process` directory, then add `--module "$PROCESS_MODULE"` to the commands in steps 5 and 6 and `'spec/evidence/*.md'` to the files in step 5.

In FR, NFR, TC, and Inspections documents, write the target as an `ix://` address: `ix://example/my-product/CTRL-001`. Replace `example/my-product` with your repository name, here and in step 6. The FR and TC skeletons already have a `relationships` list: replace its example entry.

For example, add this to the frontmatter of the hazardous-situation document:

```yaml
relationships:
  - target: HAZ-001
    type: arises_from
```

4. Set the residual-risk decision to `accepted` or `not_accepted` only after a named person has decided. Include the person's name and rationale. Use `undecided` while the decision is open.

Quire checks record shapes and required graph links. The named person decides residual-risk acceptability.

5. Validate the records with all three modules so Quire can resolve their types and links:

```bash
quire validate --scope . \
  --module "$ISO_MODULE" \
  --module "$SAFETY_MODULE" \
  --module "$SECURITY_MODULE" \
  'spec/safety/*.md'
```

6. Check the required safety relations across the corpus:

```bash
quire relations --repo example/my-product="$PWD" \
  --module "$ISO_MODULE" \
  --module "$SAFETY_MODULE" \
  --module "$SECURITY_MODULE" \
  --relation hazard-has-mitigation \
  --relation hazard-has-situation \
  --relation situation-has-hazard \
  --relation situation-has-harm \
  --relation control-has-requirement \
  --relation control-has-implementation-verification \
  --relation control-has-effectiveness-verification \
  --relation estimate-has-situation \
  --relation post-control-assumes-control \
  --relation post-control-estimate-has-decision \
  --relation residual-risk-has-estimate \
  --relation residual-risk-has-policy
```

## Result

Step 5 accepts the document shapes. Step 6 lists each selected relation with its rows. Read the rows: this command exits 0 even when a row is `uncovered`. Resolve each `uncovered` row before release. A relation with no rows has checked nothing, so confirm that the record it starts from exists and has the links from step 3.

Rows can also show `unverified` or `not-tracked`. These describe verification tracking, separately from whether the link exists. `--strict` also fails on `unverified` rows, when the selection has no rows, and when every row is `not-tracked`, so it can fail when every row is `covered`. Use the row states when this check is a release gate for these links.

The named person makes the residual-risk decision.
