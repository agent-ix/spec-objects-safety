"""Manifest shape, and the structural assertions over it.

Conformance to the FR-035 module-manifest schema is not asserted here: that
schema is filament-core-service's, and this module holds no copy of it
(PLAT-902). It is observed where it is applied — Quire's registry loader
(FR-003-AC-4, FR-003-AC-6) and `quoin module install` (IT-001). Conformance to
the FR-035 schema itself is settled at activation, which this repository does
not exercise.

What is asserted here is the module against its own declarations, including
TC-004's lexicon check. That one exists because unquoted commas inside YAML
flow mappings silently truncated two definitions in `spec-objects-security`
(agent-ix/spec-objects-security#6, #8), and no schema would have caught it.
"""

from __future__ import annotations

import collections
import pathlib

import pytest
import yaml

from tests.conftest import (
    MANIFEST_PATH,
    OBJECT_TYPES,
    PENDING_ISO_VERBS,
    SKELETONS_DIR,
)


def _manifest() -> dict:
    return yaml.safe_load(MANIFEST_PATH.read_text())


@pytest.mark.trace("TC-002", "FR-001-AC-1")
def test_manifest_loads() -> None:
    manifest = _manifest()
    assert manifest["manifest_version"] == "1.0.0"
    assert manifest["name"] == "spec-objects-safety"
    assert manifest["version"]
    assert isinstance(manifest.get("object_types", []), list)


@pytest.mark.trace("TC-002", "FR-001-AC-1")
def test_object_types_are_well_formed() -> None:
    types = {t["name"]: t for t in _manifest()["object_types"]}
    assert sorted(types) == sorted(OBJECT_TYPES)
    for name, entry in types.items():
        assert entry.get("data_schema"), f"{name}: declares a data_schema"
        # A policy is a leaf: it names levels and links to nothing.
        if name != "acceptability_policy":
            assert entry.get("allowed_links"), f"{name}: declares allowed_links"


@pytest.mark.trace(
    "TC-007", "FR-001-AC-7", "FR-001-CON-2", "FR-402-CON-1", "FR-402-AC-5"
)
def test_no_verb_outside_the_declared_iso_vocabulary() -> None:
    """Every `allowed_links` verb already exists in the iso edge vocabulary.

    spec-artifacts-iso FR 004's first criterion for adding a verb is "check the
    existing 76 — a near-synonym is a reason not to add, not a reason to add".
    The ticket that asked for this module (agent-ix/spec-objects-security#7)
    assumed `causes` and `contributes_to` would be added. Applying the criteria
    it asked for says not to: `arises_from` records the same fact from the
    hazard end, and a hazard arising from several failure modes is several
    `arises_from` edges, so `contributes_to` would be a second word for one
    thing.

    This test fails if a future edit reaches for a new verb before the
    vocabulary has one — which is the moment to argue the case in iso, not
    here.
    """
    import spec_artifacts_iso

    iso_manifest = (
        pathlib.Path(spec_artifacts_iso.__file__).resolve().parent / "manifest.yaml"
    )
    iso = yaml.safe_load(iso_manifest.read_text())
    declared = set(iso.get("edge_types") or {})
    # Inverse labels are authorable without being forward keys (quire-rs
    # FR 041 AC 2), so they count as declared too.
    declared |= {
        e["inverse"] for e in (iso.get("edge_types") or {}).values() if e.get("inverse")
    }

    used = {
        verb
        for t in _manifest()["object_types"]
        for verb in (t.get("allowed_links") or {})
    }
    unknown = sorted(used - declared - PENDING_ISO_VERBS)
    assert not unknown, (
        f"verbs not in the iso vocabulary: {unknown}. Adding one is an "
        "spec-artifacts-iso change with FR 004's criteria to satisfy, not a "
        "local mint."
    )


@pytest.mark.trace("FR-404-AC-6")
def test_tension_links_and_completeness_rules_are_manifest_data() -> None:
    manifest = _manifest()
    tension = next(
        item for item in manifest["object_types"] if item["name"] == "tension"
    )
    assert set(tension["allowed_links"]) == {"conflicts_with", "resolved_by"}

    relations = manifest["traceability"]["required_relations"]
    by_name = {item["name"]: item for item in relations}
    assert by_name["resolved-tension-has-link"] == {
        "name": "resolved-tension-has-link",
        "from": "tension",
        "where": {"field": "status", "values": ["resolved-by-design"]},
        "edges": ["resolved_by"],
        "to": [],
        "direction": "outgoing",
        "check": "resolved-tension-without-link",
    }
    assert by_name["tension-is-not-open"] == {
        "name": "tension-is-not-open",
        "from": "tension",
        "where": {"field": "status", "values": ["open"]},
        "edges": ["resolved_by"],
        "to": [],
        "direction": "outgoing",
        "check": "open-tension",
    }
    assert {
        "hazard-has-mitigation",
        "failure-mode-has-mitigation",
        "safety-nfr-has-mitigation-target",
    } <= set(by_name)


@pytest.mark.trace("TC-003", "FR-001-AC-2", "FR-001-AC-3", "StR-001-VC-1")
def test_hazard_and_failure_mode_are_separate_types() -> None:
    """A hazard is not a variety of failure mode.

    A failure mode answers "what breaks"; a hazard answers "what state must
    never be reached". STPA exists because the second is not derivable from the
    first — components each behaving exactly as specified can still reach a
    harmful state together. Modelling hazards as a `failure_mode` variant would
    lose precisely those, and would force one table to mean two things: the
    FMEA triple (effect, cause, detection) is a different shape from the hazard
    assessment (severity, likelihood).
    """
    types = {t["name"]: t for t in _manifest()["object_types"]}

    hazard_tables = types["hazard"]["body_extraction"]["yield_pattern"]["match"]
    assert hazard_tables["assessment"]["assert"]["columns"] == [
        "Severity",
        "Likelihood",
        "Rationale",
    ]
    assert hazard_tables["condition"]["required"] is True
    # Deliberately optional: an identified-but-unmitigated hazard is a real and
    # reportable state, and requiring the section would push authors to write a
    # placeholder rather than leave the gap visible.
    assert hazard_tables["mitigation"]["required"] is False

    fm_tables = types["failure_mode"]["body_extraction"]["yield_pattern"]["match"]
    assert fm_tables["analysis"]["assert"]["columns"] == [
        "Effect",
        "Cause",
        "Detection",
    ]


@pytest.mark.trace("TC-004", "FR-001-AC-6")
def test_lexicon_entries_are_whole() -> None:
    """Every lexicon entry is exactly `{definition: <non-empty string>}`.

    Asserted structurally from day one because of the defect it prevents: an
    unquoted comma inside a YAML flow mapping is read as an entry separator, so
    `{definition: a recorded, tamper-evident event trail}` silently becomes a
    truncated definition plus a junk key. The file reads correctly to a human
    and is wrong to every consumer (agent-ix/spec-objects-security#6).
    """
    lexicon = _manifest().get("lexicon") or {}
    assert lexicon, "the module declares a lexicon"
    malformed = {
        term: entry
        for term, entry in lexicon.items()
        if not isinstance(entry, dict)
        or set(entry) != {"definition"}
        or not str(entry.get("definition", "")).strip()
    }
    assert not malformed, (
        "lexicon entries must be exactly {definition: <text>} — an entry with "
        f"extra keys is an unquoted comma inside a flow mapping: {malformed}"
    )


@pytest.mark.trace("TC-005", "FR-001-AC-4")
def test_every_object_type_ships_a_skeleton() -> None:
    for name in OBJECT_TYPES:
        assert (SKELETONS_DIR / f"{name}.md").is_file(), f"{name}: ships a skeleton"


@pytest.mark.trace("TC-005", "FR-001-AC-4")
def test_skeleton_headings_match_the_declared_contract() -> None:
    """Each skeleton supplies exactly the sections its contract requires.

    The FR 002 I1/I2 parity property: a skeleton that drifts from its contract
    teaches authors the wrong shape, and nothing else would catch it.
    """
    import re

    types = {t["name"]: t for t in _manifest()["object_types"]}
    for name in OBJECT_TYPES:
        text = (SKELETONS_DIR / f"{name}.md").read_text()
        headings = re.findall(r"^## (.+)$", text, flags=re.MULTILINE)
        match = types[name]["body_extraction"]["yield_pattern"]["match"]

        required = {
            spec.get("after_heading") or spec.get("under_section")
            for spec in match.values()
            if isinstance(spec, dict) and spec.get("required")
        } - {None}
        assert required <= set(headings), (
            f"{name}: skeleton is missing required sections "
            f"{sorted(required - set(headings))}"
        )


@pytest.mark.trace("TC-010", "FR-001-AC-4")
def test_tc010_hazard_coverage_is_declared_not_coded() -> None:
    """FR 001 AC-4 (TC 010): bidirectional hazard coverage is manifest data.

    Assumptions: quire-rs FR 058 reads
    ``traceability.required_relations``; the engine holds no archetype name,
    no verb and no direction.

    Criteria:
      * a hazard and a failure mode each carry an obligation to be mitigated;
      * each has its OWN ``trace:<check>`` key, so a repository can promote
        unmitigated hazards to ``error`` while failure-mode coverage is still
        being backfilled (quire-rs FR 057);
      * ``direction`` is ``incoming`` — the mitigation is authored from the
        requirement's end. A hazard listing its own mitigations would duplicate
        the fact and let the two drift;
      * ``arises_from`` is declared acyclic: a hazard that transitively arises
        from itself states nothing, and no per-document check can see it
        because the defect is a property of the graph.
    """
    model = _manifest()["traceability"]
    by_name = {r["name"]: r for r in model["required_relations"]}

    assert {
        "hazard-has-mitigation",
        "failure-mode-has-mitigation",
        "safety-nfr-has-mitigation-target",
    } <= set(by_name)
    checks = {r["check"] for r in by_name.values()}
    assert {
        "unmitigated-hazard",
        "unmitigated-failure-mode",
        "unjustified-safety-nfr",
    } <= checks
    assert len(checks) == len(by_name), "each relation is independently tunable"

    assert model["acyclic_edges"] == ["arises_from"]


def _check_tokens(manifest: dict) -> list[str]:
    """The ``<check>`` of every ``trace:<check>`` key the module declares.

    One per required relation, and ``cyclic-<verb>`` for each
    ``acyclic_edges`` entry (FR 304).
    """
    model = manifest["traceability"]
    relations = model["required_relations"]
    cycles = model["acyclic_edges"]
    assert relations and cycles, "the scan has both kinds of entry to read"
    return [relation["check"] for relation in relations] + [
        f"cyclic-{verb}" for verb in cycles
    ]


@pytest.mark.trace("NFR-300-M-2")
def test_no_relation_is_an_error_by_default() -> None:
    """NFR 300: no completeness relation ships at ``error``.

    A relation's severity is the module's ``grammar_severity`` entry for its
    ``trace:<check>`` key, and the engine's advisory default without one.
    """
    manifest = _manifest()
    severities = manifest.get("grammar_severity") or {}

    errors = [
        check
        for check in _check_tokens(manifest)
        if severities.get(f"trace:{check}") == "error"
    ]
    assert errors == []


@pytest.mark.trace("NFR-300-M-3")
def test_no_check_token_is_declared_by_two_relations() -> None:
    """NFR 300: each relation, cycle entries included, owns its token."""
    counts = collections.Counter(_check_tokens(_manifest()))
    assert [check for check, count in counts.items() if count > 1] == []


@pytest.mark.trace("TC-107", "FR-009-AC-10")
def test_tc107_hazard_and_failure_mode_relations_keep_unconstrained_targets() -> None:
    relations = _manifest()["traceability"]["required_relations"]
    by_name = {relation["name"]: relation for relation in relations}

    for name, kind in (
        ("hazard-has-mitigation", "hazard"),
        ("failure-mode-has-mitigation", "failure_mode"),
    ):
        relation = by_name[name]
        assert relation["from"] == kind
        assert relation["edges"] == ["mitigates"]
        assert relation["to"] == []
        assert relation["direction"] == "incoming"


@pytest.mark.trace("TC-099", "FR-009-AC-1")
def test_tc099_safety_nfr_relation_is_declared_with_a_where_selector() -> None:
    """FR 009 AC-1 (TC 099): the reverse relation is manifest data."""
    relations = _manifest()["traceability"]["required_relations"]
    (relation,) = [r for r in relations if r["from"] == "NFR"]
    assert relation["where"] == {"field": "quality_attribute", "values": ["safety"]}
    assert relation["edges"] == ["mitigates"]
    assert relation["to"] == ["hazard", "failure_mode"]
    assert relation["direction"] == "outgoing"
    assert relation["check"] == "unjustified-safety-nfr"


@pytest.mark.trace("TC-011", "FR-001-AC-4")
def test_tc011_the_relation_vocabulary_is_the_declared_one() -> None:
    """FR 001 AC-4 (TC 011): every verb and kind a relation names is real.

    Assumptions: quire-rs CR-075 reports a relation naming a kind nothing
    declares, because such a relation matches nothing and checks nothing.
    Criteria: each relation's ``from`` is an object type this module declares,
    and each verb is in the shared iso vocabulary — caught here, at author
    time, rather than as a runtime advisory.
    """
    manifest = _manifest()
    declared = {o["name"] for o in manifest["object_types"]}
    import spec_artifacts_iso

    iso_path = (
        pathlib.Path(spec_artifacts_iso.__file__).resolve().parent / "manifest.yaml"
    )
    iso = yaml.safe_load(iso_path.read_text())
    edge_types = iso.get("edge_types") or {}
    # A relation may also start from a kind spec-artifacts-iso declares (`NFR`).
    iso_kinds = {a["name"] for a in iso.get("artifact_types") or []}
    assert "NFR" in iso_kinds, "the iso module declares no NFR archetype"
    # Inverse labels are authorable without being forward keys (quire-rs
    # FR 041 AC 2), so they count as declared too — `mitigates` is one.
    vocabulary = set(edge_types) | {
        e["inverse"] for e in edge_types.values() if e.get("inverse")
    }

    import spec_objects_security

    security_path = (
        pathlib.Path(spec_objects_security.__file__).resolve().parent / "manifest.yaml"
    )
    security = yaml.safe_load(security_path.read_text())
    # A relation may also start from a kind spec-objects-security declares
    # (`control`), scoped by `when_any` to the controls used as risk controls.
    security_kinds = {o["name"] for o in security.get("object_types") or []}
    assert "control" in security_kinds, "the security module declares no control"
    kinds = declared | iso_kinds | security_kinds
    for relation in manifest["traceability"]["required_relations"]:
        assert relation["from"] in kinds, relation["from"]
        for condition in relation.get("when_any", []):
            assert condition["verb"] in vocabulary | PENDING_ISO_VERBS, condition[
                "verb"
            ]
            assert set(condition["other"]) <= kinds, condition["other"]
        for verb in relation["edges"]:
            assert (
                verb in vocabulary | PENDING_ISO_VERBS
            ), f"{verb} is not in the iso edge vocabulary"
    for verb in manifest["traceability"]["acyclic_edges"]:
        assert verb in vocabulary, f"{verb} is not in the iso edge vocabulary"
