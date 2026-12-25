# spec-objects-safety

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

> Filament Module: safety ObjectTypes (hazard, failure_mode) — IEC 61508 / ISO 26262 / FMEA

---

## 🧭 What this module ships

The package root **is** the Filament module. `spec_objects_safety/manifest.yaml`
declares twenty object types — among them `hazard` (a system state that can
lead to harm) and `failure_mode` (the manner in which a component fails), the
hazardous situation and harm they lead to, risk estimates, the acceptability
policy and the decisions on residual risk, the risk management plan and review,
authored requirement tensions, generic use scenarios, use errors and
usability evaluations, and the roles that people held in a release with the
independence rules they are compared with — with their body contracts, their authoring skeletons,
the domain lexicon, and the `traceability` model that reports, among
other gaps, a hazard nothing mitigates.

A rejected, expired or not-yet-valid control mitigates nothing. The manifest
therefore requires `spec-objects-security` `^0.3.0` in `depends_on`, a range
matched against the manifest `version` field. `quire validate` does not read that
entry, but `quire relations` refuses when it is not met. With no Security module,
or with release 0.20.0 or earlier, validation fails with `declared-model-dropped`.

It is a **semantic module** (quoin FR-070): the archetypes are
authored in `typespec/main.tsp` against `@agent-ix/semantic-core`, emitted to
JSON Schema 2020-12 under `spec_objects_safety/schemas/`, and referenced from
the manifest by path.

The rule those schemas exist to enforce: every scored axis — severity,
likelihood, ISO 26262 exposure and controllability, FMEA detection — admits
either its own ordinal scale **or** one of `unknown`, `not_assessed`,
`not_applicable`. Those three share no member with any scale, so an axis nobody
looked at can never be read, sorted or scored as a safe one. Nothing here
defaults a safety judgement, and `status: accepted` requires a `provenance`
naming who accepted the risk and when.

## Contract assets

- `typespec/main.tsp` is the only definition of the types, built on
  `@agent-ix/semantic-core` without redeclaring its grammar items.
- `spec_objects_safety/schemas/` holds the JSON Schemas the official
  `@typespec/json-schema` emitter writes from it through
  `scripts/generate-schemas.mjs` (`make schemas`). Never edit them by hand;
  `make schemas-check` fails when they drift from the source.
- `spec_objects_safety/manifest.yaml` is written by hand: the semantic block,
  the exported object types, their allowed links, Markdown extraction, the
  advisory lint rules and the `traceability` relations.
- `spec_objects_safety/skeletons/` holds one starter artifact per object type,
  plus `sysml` fence alternates for hazard and failure mode. Every skeleton
  validates as shipped. Judgement and decision skeletons use clearly labelled
  fictional values that must be replaced before use; they are not evidence of
  an assessment, decision or approval.
- `spec_objects_safety/policies/` holds independence policies that a project copies
  and changes. `rail-software-independence.md` is built only from the free public
  descriptions that it lists.
- `crates/role-independence/` is the crate `agent-ix-role-independence`. It takes the
  `release_roles` and `independence_policy` records that `quire extract --semantic`
  gives and the approval trails of Engineering Assurance, and reports each rule that
  is not met and each fact that is missing. See
  [How to record who held each role in a release](docs/how-to-record-who-held-each-role.md).

The npm package ships only the manifest, schemas, skeletons, policies, README and
LICENSE; `scripts/stage-npm.mjs` stages them at pack time.

## Development

The tooling is the official TypeSpec compiler for the types and Rust for the
tests. There is no Python.

```bash
make install        # npm ci: TypeSpec compiler, JSON Schema emitter, semantic-core
make schemas        # emit spec_objects_safety/schemas/ from typespec/main.tsp
make modules        # build the pinned Quire CLI and install upstream modules into tools/
make test           # cargo test: Quire over tests/fixtures and the skeletons
make lint           # schemas-check, cargo fmt --check, clippy
```

`cargo test` runs six suites. `corpus` validates the synthetic risk file in
`tests/fixtures/valid/` (the safety declarations, with the controls,
requirements, verifications, threat, vulnerability, SOUP record, part and ADR
they link to from the upstream modules) with `quire validate --okf --strict`
and expects no findings; each case in `tests/fixtures/invalid/<case>/` replaces
or adds a few of those files and must raise every diagnostic its
`expected-diagnostic.txt` names. `records` checks what
`quire extract --semantic` reads from the valid corpus. `skeletons` validates
each shipped skeleton against this module, including judgement and decision
skeletons. `manifest` checks that Quire refuses an
unknown `semantic` key by name, that the completeness findings are warnings
that `--severity trace:<check>=error` escalates one at a time, and that
`quire lint` applies the lint rules. `role_independence` runs the crate over
extracted records. `control_in_force` checks that only a control in force
mitigates or is assumed. The corpus writes its invariants as
`filament` clauses, because strict validation refuses `ocl` clauses Quire
carries unchecked. The Cargo package at the root is test-only, and no
crate here is published or in the npm package. The Quire CLI and the upstream modules the corpus loads
are pinned in the `Makefile` and `tools/package.json`.

To add a rule, add the record to `valid/` if it needs one, then one
`invalid/<case>/` holding only the changed or added files and the diagnostic it
must raise.
