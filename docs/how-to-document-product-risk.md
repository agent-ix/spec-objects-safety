---
type: how-to
description: "Connect a product hazard to controls, estimates, and a human residual-risk decision."
tool_versions: "Quoin 0.38.2; Quire 0.53.5; ISO module v0.28.0; Safety module v0.9.0"
---

# How to document product risk

Use the safety module to connect a hazard to a hazardous situation, harms, controls, risk estimates, and a person's residual-risk decision.

## Steps

1. Run `quoin module ensure-defaults`. Set `ISO_MODULE` and `SAFETY_MODULE` to the installed module directories from `quoin module list`.

2. Start from the module skeletons and create one record for each concept:

```bash
mkdir -p spec/safety
cp "$SAFETY_MODULE/skeletons/hazard.md" spec/safety/HAZ-001.md
cp "$SAFETY_MODULE/skeletons/hazardous_situation.md" spec/safety/SIT-001.md
cp "$SAFETY_MODULE/skeletons/risk_estimate.md" spec/safety/EST-001.md
cp "$SAFETY_MODULE/skeletons/residual_risk.md" spec/safety/RR-001.md
```

Write a hazard as a system state. Write a hazardous situation as the case where that state coincides with something that can be harmed. Put the severity and probability judgment on the estimate, with its author and date.

3. Connect records with frontmatter relationships. A situation points to its hazard with `arises_from`; an estimate points to the situation with `estimates`. A post-control estimate also names the controls it assumes. A residual-risk record points to the post-control estimate and the project's acceptability policy. Add the corresponding harm, control, implementation and effectiveness verification, and policy records for the product.

For example, add this relationship to the hazardous-situation document:

```yaml
relationships:
  - target: HAZ-001
    type: arises_from
```

4. Set the residual-risk decision to `accepted` or `not_accepted` only after a named person has decided. Include the person's name and rationale. Use `undecided` while the decision is open.

Quire checks record shapes and required graph links. The named person decides residual-risk acceptability.

5. Validate the safety records with both modules so Quire can resolve their shared edge types:

```bash
quire validate --scope . \
  --module "$ISO_MODULE" \
  --module "$SAFETY_MODULE" \
  'spec/safety/*.md'
```

6. Check the required safety relations across the corpus:

```bash
quire relations --repo agent-ix/my-product="$PWD" \
  --module "$ISO_MODULE" \
  --module "$SAFETY_MODULE" \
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
  --relation residual-risk-has-policy \
  --strict
```

## Result

Quire accepts the document shapes and reports the selected safety relations. With `--strict`, it exits nonzero while selected relations remain uncovered. Resolve each uncovered relation before release. The named person makes the residual-risk decision.
