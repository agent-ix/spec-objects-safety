"""FR-202, FR-203, FR-204 and FR-205: the chain edges and the estimate and
control links, over document bundles validated by the `quire` CLI.

Fixtures are this module's own skeletons plus the installed
`spec-objects-security` control skeleton and the `spec-artifacts-iso` FR and IT
skeletons. Nothing is copied into this repository.

`estimates` and `assumes` are verbs `spec-artifacts-iso` has not declared yet
(PLAT-1676), so the engine reports `UnknownEdgeType` for them as an advisory at
module load; every run below exits 0 regardless. `quire extract` reads one
document and returns authored edges only; incoming-edge resolution needs a
repository-level Quire graph operation and is not asserted by these tests.
"""

from __future__ import annotations

import importlib.util
import os
import pathlib
import re
import shutil
import subprocess

import pytest
import yaml

REPO_ROOT = pathlib.Path(__file__).resolve().parent.parent
PACKAGE_ROOT = REPO_ROOT / "spec_objects_safety"
SKELETONS_DIR = PACKAGE_ROOT / "skeletons"

pytestmark = pytest.mark.integration

QUIRE_ENV = "QUIRE_BIN"
LOCAL = "ix://agent-ix/spec-objects-safety"


def _module(package: str) -> pathlib.Path:
    spec = importlib.util.find_spec(package)
    if spec is None or not spec.origin:
        pytest.fail(f"{package} is not installed")
    return pathlib.Path(spec.origin).parent


def _quire() -> str:
    found = os.environ.get(QUIRE_ENV) or shutil.which("quire")
    if not found:
        pytest.fail(f"the `quire` CLI is not on PATH and {QUIRE_ENV} is unset")
    return found


def _with_edges(text: str, edges) -> str:
    block = "".join(f"  - target: {t}\n    type: {v}\n" for v, t in edges)
    text = re.sub(r"^relationships:\n(?:  .*\n)+", "", text, count=1, flags=re.M)
    return (
        re.sub(r"\n---\n<!--", f"\nrelationships:\n{block}---\n<!--", text, count=1)
        if block
        else text
    )


def _write(root, name, source, new_id, old_id, edges=()):
    text = (source / f"{name}.md").read_text().replace(old_id, new_id)
    (root / f"{new_id}.md").write_text(_with_edges(text, edges))


def hazard(root, hid="HAZ-001"):
    _write(root, "hazard", SKELETONS_DIR, hid, "HAZ-001")


def situation(root, sid, *arises_from):
    _write(
        root,
        "hazardous_situation",
        SKELETONS_DIR,
        sid,
        "SIT-001",
        [("arises_from", t) for t in arises_from],
    )


def harm(root, mid, *arises_from):
    _write(
        root,
        "harm",
        SKELETONS_DIR,
        mid,
        "HARM-001",
        [("arises_from", t) for t in arises_from],
    )


def estimate(root, eid, phase="post_control", severity="critical", **edges):
    text = (SKELETONS_DIR / "risk_estimate.md").read_text().replace("EST-001", eid)
    for placeholder, value in (
        ("<pre_control | post_control>", phase),
        ("<severity>", severity),
        ("<probability>", "remote"),
        ("<why this person judges it so>", "Survivable."),
        ("<person>", "A. Person"),
        ("<date or UTC timestamp>", "2026-11-12"),
    ):
        text = text.replace(placeholder, value)
    pairs = [("estimates", t) for t in edges.get("estimates", ())]
    pairs += [("assumes", t) for t in edges.get("assumes", ())]
    (root / f"{eid}.md").write_text(_with_edges(text, pairs))


def control(root, cid="CTRL-001"):
    text = (_module("spec_objects_security") / "skeletons" / "control.md").read_text()
    (root / f"{cid}.md").write_text(text.replace("CTRL-001", cid))


DECISION_FILL = {
    "<undecided, accepted or not_accepted>": "accepted",
    "<why the person decided so>": "Within the policy.",
    "<person who decided, empty while undecided>": "A. Person",
    "<the benefit that justifies the residual risks>": "Faster braking.",
    "<product>": "Brake controller",
}


def decision_doc(root, kind, did, old_id, edges=()):
    """A filled residual_risk, benefit_risk or evaluation carrying `edges`."""
    text = (SKELETONS_DIR / f"{kind}.md").read_text().replace(old_id, did)
    for placeholder, value in DECISION_FILL.items():
        text = text.replace(placeholder, value)
    (root / f"{did}.md").write_text(_with_edges(text, edges))


def residual_risk(root, rid, *, estimate=(), policy=()):
    edges = [("estimate", t) for t in estimate] + [("references", t) for t in policy]
    decision_doc(root, "residual_risk", rid, "RR-001", edges)


def benefit_risk(root, bid, *covers):
    decision_doc(
        root, "benefit_risk", bid, "BR-001", [("references", t) for t in covers]
    )


def evaluation(root, oid, *considers):
    decision_doc(
        root,
        "overall_residual_risk_evaluation",
        oid,
        "ORE-001",
        [("references", t) for t in considers],
    )


def policy(root, pid="POL-001"):
    text = (
        (SKELETONS_DIR / "acceptability_policy.md").read_text().replace("POL-001", pid)
    )
    for placeholder, value in (
        ("<severity level>", "minor"),
        ("<probability level>", "rare"),
        ("<region>", "acceptable"),
        ("<true or false>", "false"),
    ):
        text = text.replace(placeholder, value)
    (root / f"{pid}.md").write_text(text)


PLAN_FILL = {
    "<what the plan covers>": "Brake controller, whole lifecycle.",
    "<responsibility>": "Keep the risk file current.",
    "<person or role>": "Safety lead",
    "<planned verification method>": "Test against the control requirements.",
    "<the controls it verifies>": "Every risk control.",
    "<production or post-production activity>": "Review field reports.",
    "<how it is carried out>": "Quarterly review by the safety lead.",
}


def plan(root, pid, *references):
    """A filled risk_management_plan carrying `references` edges."""
    text = (SKELETONS_DIR / "risk_management_plan.md").read_text()
    text = text.replace("RMP-001", pid)
    for placeholder, value in PLAN_FILL.items():
        text = text.replace(placeholder, value)
    (root / f"{pid}.md").write_text(
        _with_edges(text, [("references", t) for t in references])
    )


REVIEW_FILL = {
    "<person who reviewed>": "A. Reviewer",
    "<yes, partly or no>": "yes",
    "<ready or not_ready>": "ready",
    "<the reviewer's statement>": "The plan was carried out.",
}


def review(root, rid, plans=(), evaluations=(), fill=None):
    """A filled risk_management_review reviewing `plans`, referencing `evaluations`."""
    text = (SKELETONS_DIR / "risk_management_review.md").read_text()
    text = text.replace("RMR-001", rid)
    for placeholder, value in {**REVIEW_FILL, **(fill or {})}.items():
        text = text.replace(placeholder, value)
    (root / f"{rid}.md").write_text(
        _with_edges(
            text,
            [("reviews", t) for t in plans] + [("references", t) for t in evaluations],
        )
    )


def requirement(root, rid, kind, edge, target):
    """An iso FR or IT (a TC would do) carrying one edge to `target`."""
    text = (_module("spec_artifacts_iso") / "skeletons" / f"{kind}.md").read_text()
    text = text.replace(f"{kind.upper()}-001", rid)
    # The skeleton's example body links would be dangling references.
    text = re.sub(r"\[([^\]]+)\]\((?:\.\./|\./)[^)]*\)", r"\1", text)
    (root / f"{rid}.md").write_text(_with_edges(text, [(edge, target)]))


def validate(root, *flags):
    return subprocess.run(
        [
            _quire(),
            "validate",
            "--okf",
            *flags,
            "--module",
            str(_module("spec_artifacts_iso")),
            "--module",
            str(_module("spec_objects_security")),
            # spec-objects-security imports from the next two modules.
            "--module",
            str(_module("spec_objects_architecture")),
            "--module",
            str(_module("spec_artifacts_process")),
            "--module",
            str(PACKAGE_ROOT),
            str(root),
        ],
        capture_output=True,
        text=True,
    )


def findings(result, check):
    return [line for line in result.stderr.splitlines() if line.endswith(f"[{check}]")]


def clean_of_edge_errors(result):
    assert result.returncode == 0, result.stderr
    for token in ("disallowed-edge-target", "dangling-reference", "[unknown-type]"):
        assert token not in result.stderr, result.stderr


@pytest.mark.trace("FR-202-AC-1")
def test_a_hazard_situation_harm_chain_validates(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    harm(tmp_path, "HARM-001", "SIT-001")
    clean_of_edge_errors(validate(tmp_path))


@pytest.mark.trace("FR-202-AC-7")
def test_a_situation_may_arise_from_two_hazards(tmp_path):
    hazard(tmp_path, "HAZ-001")
    hazard(tmp_path, "HAZ-002")
    situation(tmp_path, "SIT-001", "HAZ-001", "HAZ-002")
    clean_of_edge_errors(validate(tmp_path))


@pytest.mark.trace("FR-202-AC-3")
def test_a_chain_edge_to_another_type_is_disallowed_naming_the_type(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    harm(tmp_path, "HARM-001", "SIT-001")
    situation(tmp_path, "SIT-002", "HARM-001")
    harm(tmp_path, "HARM-002", "HAZ-001")
    lines = findings(validate(tmp_path), "disallowed-edge-target")
    assert any("SIT-002.md" in line and "'harm'" in line for line in lines), lines
    assert any("HARM-002.md" in line and "'hazard'" in line for line in lines), lines


@pytest.mark.trace("FR-202-AC-8")
def test_strict_validate_fails_on_an_undeclared_arises_from_target(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-999")
    result = validate(tmp_path, "--strict")
    assert result.returncode != 0, result.stderr
    line = next(iter(findings(result, "dangling-reference")), "")
    assert "SIT-001.md" in line and "arises_from" in line and "HAZ-999" in line, line


@pytest.mark.trace("FR-202-AC-8")
def test_strict_validate_fails_on_a_harm_that_names_an_undeclared_situation(tmp_path):
    harm(tmp_path, "HARM-001", "SIT-999")
    result = validate(tmp_path, "--strict")
    assert result.returncode != 0, result.stderr
    line = next(iter(findings(result, "dangling-reference")), "")
    assert "HARM-001.md" in line and "arises_from" in line and "SIT-999" in line, line


@pytest.mark.trace("FR-203-AC-8")
def test_an_estimates_edge_to_a_hazard_is_disallowed_naming_the_type(tmp_path):
    hazard(tmp_path)
    estimate(tmp_path, "EST-001", estimates=["HAZ-001"])
    lines = findings(validate(tmp_path), "disallowed-edge-target")
    assert any("EST-001.md" in line and "'hazard'" in line for line in lines), lines


@pytest.mark.trace("FR-203-AC-10", "FR-203-AC-11", "FR-204-AC-6")
def test_estimates_of_one_situation_and_of_two_validate_without_a_choice(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    situation(tmp_path, "SIT-002", "HAZ-001")
    estimate(tmp_path, "EST-001", "pre_control", estimates=["SIT-001", "SIT-002"])
    control(tmp_path)
    estimate(
        tmp_path, "EST-002", "post_control", estimates=["SIT-001"], assumes=["CTRL-001"]
    )
    result = validate(tmp_path)
    clean_of_edge_errors(result)
    assert findings(result, "post-control-without-control") == [], result.stderr
    assert findings(result, "estimate-without-situation") == [], result.stderr
    # The engine's own "selected because `phase` is ..." wording is not a choice
    # among estimates.
    stderr = result.stderr.replace("selected because", "")
    for word in ("primary", "preferred", "selected", "upper"):
        assert word not in stderr, result.stderr


@pytest.mark.trace("FR-203-AC-12")
def test_a_hazard_assessment_and_an_estimate_of_its_situation_coexist(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    estimate(
        tmp_path, "EST-001", "pre_control", severity="marginal", estimates=["SIT-001"]
    )
    clean_of_edge_errors(validate(tmp_path))


@pytest.mark.trace("FR-204-AC-1")
def test_a_post_control_estimate_may_assume_a_control(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    control(tmp_path)
    estimate(tmp_path, "EST-001", estimates=["SIT-001"], assumes=["CTRL-001"])
    clean_of_edge_errors(validate(tmp_path))


@pytest.mark.trace("FR-204-AC-3")
def test_an_assumes_edge_to_a_hazard_is_disallowed_naming_hazard(tmp_path):
    hazard(tmp_path)
    estimate(tmp_path, "EST-001", assumes=["HAZ-001"])
    lines = findings(validate(tmp_path), "disallowed-edge-target")
    assert any("EST-001.md" in line and "'hazard'" in line for line in lines), lines


@pytest.mark.trace("FR-204-AC-4")
def test_strict_validate_fails_on_an_undeclared_assumes_target(tmp_path):
    estimate(tmp_path, "EST-001", assumes=["CTRL-999"])
    result = validate(tmp_path, "--strict")
    assert result.returncode != 0, result.stderr
    line = next(iter(findings(result, "dangling-reference")), "")
    assert "EST-001.md" in line and "assumes" in line and "CTRL-999" in line, line


@pytest.mark.trace("FR-204-AC-5")
def test_a_post_control_value_worse_than_the_pre_control_value_is_not_rejected(
    tmp_path,
):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    estimate(
        tmp_path, "EST-001", "pre_control", severity="minor", estimates=["SIT-001"]
    )
    estimate(
        tmp_path,
        "EST-002",
        "post_control",
        severity="catastrophic",
        estimates=["SIT-001"],
    )
    clean_of_edge_errors(validate(tmp_path))


@pytest.mark.trace("FR-205-AC-4")
def test_strict_validate_fails_on_an_undeclared_satisfies_target(tmp_path):
    requirement(tmp_path, "FR-901", "fr", "satisfies", f"{LOCAL}/CTRL-999")
    result = validate(tmp_path, "--strict")
    assert result.returncode != 0, result.stderr
    lines = findings(result, "dangling-reference")
    assert any(
        "FR-901.md" in x and "satisfies" in x and "CTRL-999" in x for x in lines
    ), lines


@pytest.mark.trace("FR-205-AC-1", "FR-205-AC-2")
def test_requirement_and_verification_edges_resolve_to_a_declared_control(tmp_path):
    """The edges resolve to the control: dropping the control makes the same
    edges dangle, so the clean run is evidence the target was found."""
    requirement(tmp_path, "FR-901", "fr", "satisfies", f"{LOCAL}/CTRL-001")
    requirement(
        tmp_path, "IT-901", "it", "verifies_implementation", f"{LOCAL}/CTRL-001"
    )
    requirement(tmp_path, "TC-901", "tc", "verifies_effectiveness", f"{LOCAL}/CTRL-001")

    def dangling():
        result = validate(tmp_path, "--strict")
        assert "disallowed-edge-target" not in result.stderr, result.stderr
        return [
            line
            for line in findings(result, "dangling-reference")
            if "CTRL-001" in line
            and (
                "'satisfies'" in line
                or "'verifies_implementation'" in line
                or "'verifies_effectiveness'" in line
            )
        ]

    assert len(dangling()) == 3
    control(tmp_path)
    assert dangling() == []


@pytest.mark.trace("FR-202-AC-9")
def test_a_cycle_through_the_chain_edges_is_reported(tmp_path):
    situation(tmp_path, "SIT-001", "HARM-001")
    harm(tmp_path, "HARM-001", "SIT-001")
    result = validate(tmp_path)
    assert findings(result, "cyclic-arises_from"), result.stderr


def _count(result, check):
    return len(findings(result, check))


@pytest.mark.trace("FR-203-AC-9")
def test_an_estimate_with_no_estimates_edge_is_reported_once_and_the_edge_clears_it(
    tmp_path,
):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    estimate(tmp_path, "EST-001", "pre_control")
    result = validate(tmp_path)
    lines = findings(result, "estimate-without-situation")
    assert len(lines) == 1 and "EST-001" in lines[0], result.stderr
    assert lines[0].startswith("warning:") and result.returncode == 0

    estimate(tmp_path, "EST-001", "pre_control", estimates=["SIT-001"])
    assert _count(validate(tmp_path), "estimate-without-situation") == 0


@pytest.mark.trace("FR-204-AC-2")
def test_a_post_control_estimate_with_no_control_is_reported_once_and_assumes_clears_it(
    tmp_path,
):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    control(tmp_path)
    estimate(tmp_path, "EST-001", "post_control", estimates=["SIT-001"])
    result = validate(tmp_path)
    lines = findings(result, "post-control-without-control")
    assert len(lines) == 1 and "EST-001" in lines[0], result.stderr
    assert lines[0].startswith("warning:") and result.returncode == 0

    estimate(
        tmp_path, "EST-001", "post_control", estimates=["SIT-001"], assumes=["CTRL-001"]
    )
    assert _count(validate(tmp_path), "post-control-without-control") == 0


@pytest.mark.trace("FR-204-AC-7")
def test_a_pre_control_estimate_is_never_reported_for_missing_controls(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    estimate(tmp_path, "EST-001", "pre_control", estimates=["SIT-001"])
    assert _count(validate(tmp_path), "post-control-without-control") == 0


@pytest.mark.trace("FR-204-AC-8")
def test_the_post_control_finding_is_tunable_on_its_own_key(tmp_path):
    estimate(tmp_path, "EST-001", "post_control")
    assert validate(tmp_path).returncode == 0
    result = validate(
        tmp_path, "--severity", "trace:post-control-without-control=error"
    )
    assert result.returncode != 0, result.stderr
    assert _count(result, "post-control-without-control") == 1


@pytest.mark.trace("FR-204-AC-9")
def test_an_assumes_edge_to_an_undeclared_id_does_not_satisfy_the_relation(tmp_path):
    estimate(tmp_path, "EST-001", "post_control", assumes=["CTRL-999"])
    assert _count(validate(tmp_path), "post-control-without-control") == 1


# ── FR-103 / FR-106 / FR-107: residual-risk edges ───────────────────────────


def risk_chain(root):
    hazard(root)
    situation(root, "SIT-001", "HAZ-001")
    control(root)
    estimate(root, "EST-001", estimates=["SIT-001"], assumes=["CTRL-001"])
    policy(root)


@pytest.mark.trace("FR-103-AC-1")
def test_a_residual_risk_naming_an_estimate_and_a_policy_validates(tmp_path):
    risk_chain(tmp_path)
    residual_risk(tmp_path, "RR-001", estimate=["EST-001"], policy=["POL-001"])
    clean_of_edge_errors(validate(tmp_path))


@pytest.mark.trace("FR-103-AC-4")
def test_an_estimate_edge_to_another_type_is_disallowed_naming_the_type(tmp_path):
    risk_chain(tmp_path)
    residual_risk(tmp_path, "RR-001", estimate=["HAZ-001"])
    lines = findings(validate(tmp_path), "disallowed-edge-target")
    assert any("RR-001.md" in line and "'hazard'" in line for line in lines), lines


@pytest.mark.trace("FR-103-AC-4")
def test_a_policy_edge_to_another_type_is_disallowed_naming_the_type(tmp_path):
    risk_chain(tmp_path)
    residual_risk(tmp_path, "RR-001", estimate=["EST-001"], policy=["EST-001"])
    lines = findings(validate(tmp_path), "disallowed-edge-target")
    assert any(
        "RR-001.md" in line and "'risk_estimate'" in line for line in lines
    ), lines


@pytest.mark.trace("FR-103-AC-4")
def test_strict_validate_fails_on_an_undeclared_estimate(tmp_path):
    residual_risk(tmp_path, "RR-001", estimate=["EST-999"])
    result = validate(tmp_path, "--strict")
    assert result.returncode != 0, result.stderr
    line = next(iter(findings(result, "dangling-reference")), "")
    assert "RR-001.md" in line and "estimate" in line and "EST-999" in line, line


@pytest.mark.trace("FR-106-AC-1")
def test_a_benefit_risk_covering_two_residual_risks_validates(tmp_path):
    risk_chain(tmp_path)
    residual_risk(tmp_path, "RR-001", estimate=["EST-001"], policy=["POL-001"])
    residual_risk(tmp_path, "RR-002", estimate=["EST-001"], policy=["POL-001"])
    benefit_risk(tmp_path, "BR-001", "RR-001", "RR-002")
    clean_of_edge_errors(validate(tmp_path))


@pytest.mark.trace("FR-106-AC-4")
def test_strict_validate_fails_on_an_undeclared_covered_risk(tmp_path):
    benefit_risk(tmp_path, "BR-001", "RR-999")
    result = validate(tmp_path, "--strict")
    assert result.returncode != 0, result.stderr
    line = next(iter(findings(result, "dangling-reference")), "")
    assert "BR-001.md" in line and "RR-999" in line, line


@pytest.mark.trace("FR-106-AC-6")
def test_a_benefit_risk_reference_to_a_hazard_is_disallowed_naming_hazard(tmp_path):
    hazard(tmp_path)
    benefit_risk(tmp_path, "BR-001", "HAZ-001")
    lines = findings(validate(tmp_path), "disallowed-edge-target")
    assert any("BR-001.md" in line and "'hazard'" in line for line in lines), lines


@pytest.mark.trace("FR-107-AC-1")
def test_an_evaluation_considering_residual_risks_and_benefit_risks_validates(tmp_path):
    risk_chain(tmp_path)
    residual_risk(tmp_path, "RR-001", estimate=["EST-001"], policy=["POL-001"])
    benefit_risk(tmp_path, "BR-001", "RR-001")
    evaluation(tmp_path, "ORE-001", "RR-001", "BR-001")
    clean_of_edge_errors(validate(tmp_path))


def test_an_evaluation_reference_to_a_hazard_is_disallowed_naming_hazard(tmp_path):
    hazard(tmp_path)
    evaluation(tmp_path, "ORE-001", "HAZ-001")
    lines = findings(validate(tmp_path), "disallowed-edge-target")
    assert any("ORE-001.md" in line and "'hazard'" in line for line in lines), lines


def _warns_once_then_clears(tmp_path, check, name, build_without, build_with):
    build_without()
    result = validate(tmp_path)
    lines = findings(result, check)
    assert len(lines) == 1 and name in lines[0], result.stderr
    assert lines[0].startswith("warning:") and result.returncode == 0
    build_with()
    assert _count(validate(tmp_path), check) == 0


@pytest.mark.trace("FR-103-AC-4")
def test_a_residual_risk_with_no_estimate_is_reported_once_and_the_edge_clears_it(
    tmp_path,
):
    risk_chain(tmp_path)
    _warns_once_then_clears(
        tmp_path,
        "residual-risk-without-estimate",
        "RR-001",
        lambda: residual_risk(tmp_path, "RR-001", policy=["POL-001"]),
        lambda: residual_risk(
            tmp_path, "RR-001", estimate=["EST-001"], policy=["POL-001"]
        ),
    )


@pytest.mark.trace("FR-103-AC-4")
def test_a_residual_risk_with_no_policy_is_reported_once_and_the_edge_clears_it(
    tmp_path,
):
    risk_chain(tmp_path)
    _warns_once_then_clears(
        tmp_path,
        "residual-risk-without-policy",
        "RR-001",
        lambda: residual_risk(tmp_path, "RR-001", estimate=["EST-001"]),
        lambda: residual_risk(
            tmp_path, "RR-001", estimate=["EST-001"], policy=["POL-001"]
        ),
    )


@pytest.mark.trace("FR-106-AC-2")
def test_a_benefit_risk_with_no_residual_risk_is_reported_once_and_the_edge_clears_it(
    tmp_path,
):
    risk_chain(tmp_path)
    residual_risk(tmp_path, "RR-001", estimate=["EST-001"], policy=["POL-001"])
    _warns_once_then_clears(
        tmp_path,
        "benefit-risk-without-risk",
        "BR-001",
        lambda: benefit_risk(tmp_path, "BR-001"),
        lambda: benefit_risk(tmp_path, "BR-001", "RR-001"),
    )


@pytest.mark.trace("FR-107-AC-1")
def test_an_evaluation_considering_nothing_is_reported_once_and_a_reference_clears_it(
    tmp_path,
):
    risk_chain(tmp_path)
    residual_risk(tmp_path, "RR-001", estimate=["EST-001"], policy=["POL-001"])
    _warns_once_then_clears(
        tmp_path,
        "evaluation-without-considered-record",
        "ORE-001",
        lambda: evaluation(tmp_path, "ORE-001"),
        lambda: evaluation(tmp_path, "ORE-001", "RR-001"),
    )


@pytest.mark.trace("FR-103-AC-4")
def test_a_residual_risk_relation_check_is_tunable_on_its_own_key(tmp_path):
    residual_risk(tmp_path, "RR-001", policy=["POL-001"])
    result = validate(
        tmp_path, "--severity", "trace:residual-risk-without-estimate=error"
    )
    assert result.returncode != 0, result.stderr
    assert _count(result, "residual-risk-without-estimate") == 1


@pytest.mark.trace("FR-108-AC-4")
def test_a_plan_with_no_acceptability_policy_is_reported_once_and_the_edge_clears_it(
    tmp_path,
):
    policy(tmp_path)
    _warns_once_then_clears(
        tmp_path,
        "plan-without-acceptability-criteria",
        "RMP-001",
        lambda: plan(tmp_path, "RMP-001"),
        lambda: plan(tmp_path, "RMP-001", "POL-001"),
    )


@pytest.mark.trace("FR-108-AC-5")
def test_a_plan_reference_to_a_hazard_is_disallowed_naming_hazard(tmp_path):
    hazard(tmp_path)
    plan(tmp_path, "RMP-001", "HAZ-001")
    lines = findings(validate(tmp_path), "disallowed-edge-target")
    assert any("RMP-001.md" in line and "'hazard'" in line for line in lines), lines


@pytest.mark.trace("FR-109-AC-5")
def test_a_review_missing_its_plan_or_evaluation_is_reported_until_the_edge_is_added(
    tmp_path,
):
    policy(tmp_path)
    plan(tmp_path, "RMP-001", "POL-001")
    evaluation(tmp_path, "ORE-001")
    review(tmp_path, "RMR-001")
    result = validate(tmp_path)
    for check in ("review-without-plan", "review-without-overall-evaluation"):
        lines = findings(result, check)
        assert len(lines) == 1 and "RMR-001" in lines[0], result.stderr
        assert lines[0].startswith("warning:")
    review(tmp_path, "RMR-001", plans=["RMP-001"])
    result = validate(tmp_path)
    assert _count(result, "review-without-plan") == 0
    assert _count(result, "review-without-overall-evaluation") == 1
    review(tmp_path, "RMR-001", evaluations=["ORE-001"])
    result = validate(tmp_path)
    assert _count(result, "review-without-plan") == 1
    assert _count(result, "review-without-overall-evaluation") == 0
    review(tmp_path, "RMR-001", plans=["RMP-001"], evaluations=["ORE-001"])
    result = validate(tmp_path)
    assert _count(result, "review-without-plan") == 0
    assert _count(result, "review-without-overall-evaluation") == 0


@pytest.mark.trace("FR-109-AC-6")
def test_a_review_reference_to_a_hazard_is_disallowed_naming_hazard(tmp_path):
    hazard(tmp_path)
    for edge in ({"plans": ["HAZ-001"]}, {"evaluations": ["HAZ-001"]}):
        review(tmp_path, "RMR-001", **edge)
        lines = findings(validate(tmp_path), "disallowed-edge-target")
        assert any("RMR-001.md" in line and "'hazard'" in line for line in lines), lines


@pytest.mark.trace("FR-109-AC-8")
def test_the_tooling_does_not_judge_a_review_against_the_evaluation_it_references(
    tmp_path,
):
    policy(tmp_path)
    plan(tmp_path, "RMP-001", "POL-001")
    evaluation(tmp_path, "ORE-001")
    refused = tmp_path / "ORE-001.md"
    refused.write_text(refused.read_text().replace("| accepted |", "| not_accepted |"))
    assert "| not_accepted |" in refused.read_text()
    for fill in (
        {},
        {"<yes, partly or no>": "no", "<ready or not_ready>": "not_ready"},
    ):
        review(tmp_path, "RMR-001", ["RMP-001"], ["ORE-001"], fill=fill)
        result = validate(tmp_path)
        assert result.returncode == 0, result.stderr
        assert "RMR-001" not in result.stderr, result.stderr


# ── FR-301, FR-303, FR-304: completeness relations and the cycle check ──────


def chain(root):
    hazard(root)
    situation(root, "SIT-001", "HAZ-001")
    harm(root, "HARM-001", "SIT-001")


CHAIN_CHECKS = (
    "hazard-without-situation",
    "situation-without-hazard",
    "situation-without-harm",
)


@pytest.mark.trace("FR-301-AC-1", "FR-301-AC-2")
def test_a_complete_chain_yields_no_chain_finding(tmp_path):
    chain(tmp_path)
    result = validate(tmp_path)
    assert result.returncode == 0, result.stderr
    for check in CHAIN_CHECKS:
        assert findings(result, check) == [], result.stderr


@pytest.mark.trace("FR-301-AC-3")
def test_a_hazard_with_no_situation_is_reported_by_name(tmp_path):
    hazard(tmp_path)
    harm(tmp_path, "HARM-001")
    lines = findings(validate(tmp_path), "hazard-without-situation")
    assert len(lines) == 1 and "HAZ-001" in lines[0], lines


@pytest.mark.trace("FR-301-AC-4")
def test_a_situation_with_no_harm_is_reported_and_its_hazard_is_not(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    result = validate(tmp_path)
    lines = findings(result, "situation-without-harm")
    assert len(lines) == 1 and "SIT-001" in lines[0], lines
    assert findings(result, "hazard-without-situation") == [], result.stderr


@pytest.mark.trace("FR-301-AC-5")
def test_free_text_situation_on_a_hazard_does_not_satisfy_the_relation(tmp_path):
    hazard(tmp_path)
    path = tmp_path / "HAZ-001.md"
    path.write_text(
        path.read_text().replace(
            "\n---\n<!--", "\ncontext:\n  situation: braking at speed\n---\n<!--", 1
        )
    )
    lines = findings(validate(tmp_path), "hazard-without-situation")
    assert len(lines) == 1 and "HAZ-001" in lines[0], lines


@pytest.mark.trace("FR-301-AC-6")
def test_a_harm_arising_from_an_undeclared_situation_does_not_satisfy(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    harm(tmp_path, "HARM-001", "SIT-999")
    lines = findings(validate(tmp_path), "situation-without-harm")
    assert len(lines) == 1 and "SIT-001" in lines[0], lines


@pytest.mark.trace("FR-301-AC-7")
def test_the_hazard_without_situation_check_alone_is_escalated(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001")
    harm(tmp_path, "HARM-001")
    assert validate(tmp_path).returncode == 0
    for check in CHAIN_CHECKS:
        assert len(findings(validate(tmp_path), check)) == 1, check
    tuned = validate(tmp_path, "--severity", "trace:hazard-without-situation=error")
    assert tuned.returncode != 0, tuned.stderr
    for check in CHAIN_CHECKS:
        line = findings(tuned, check)
        assert len(line) == 1, check
        is_warning = line[0].startswith("warning:")
        assert is_warning == (check != "hazard-without-situation"), line


@pytest.mark.trace("FR-301-AC-8")
def test_only_the_situation_without_a_harm_is_reported(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    situation(tmp_path, "SIT-002", "HAZ-001")
    harm(tmp_path, "HARM-001", "SIT-001")
    lines = findings(validate(tmp_path), "situation-without-harm")
    assert len(lines) == 1 and "SIT-002" in lines[0], lines


@pytest.mark.trace("FR-301-AC-9")
def test_a_situation_with_no_hazard_is_reported_until_the_edge_is_added(tmp_path):
    situation(tmp_path, "SIT-001")
    lines = findings(validate(tmp_path), "situation-without-hazard")
    assert len(lines) == 1 and "SIT-001" in lines[0], lines
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    assert findings(validate(tmp_path), "situation-without-hazard") == []


@pytest.mark.trace("FR-303-AC-1", "FR-303-AC-2")
def test_a_post_control_estimate_without_a_residual_risk_is_reported(tmp_path):
    estimate(tmp_path, "EST-001", "post_control")
    result = validate(tmp_path)
    assert result.returncode == 0, result.stderr
    lines = findings(result, "post-control-estimate-without-decision")
    assert len(lines) == 1 and "EST-001" in lines[0], lines


@pytest.mark.trace("FR-303-AC-3")
def test_a_pre_control_estimate_is_not_reported(tmp_path):
    estimate(tmp_path, "EST-001", "pre_control")
    lines = findings(validate(tmp_path), "post-control-estimate-without-decision")
    assert lines == [], lines


@pytest.mark.trace("FR-303-AC-4")
@pytest.mark.parametrize("decision", ["undecided", "accepted"])
def test_any_residual_risk_record_removes_the_decision_finding(tmp_path, decision):
    estimate(tmp_path, "EST-001", "post_control")
    residual_risk(tmp_path, "RR-001", estimate=["EST-001"])
    if decision == "undecided":
        path = tmp_path / "RR-001.md"
        path.write_text(path.read_text().replace("accepted", "undecided"))
    lines = findings(validate(tmp_path), "post-control-estimate-without-decision")
    assert lines == [], lines


@pytest.mark.trace("FR-304-AC-2")
def test_a_two_document_cycle_is_reported_once_naming_both(tmp_path):
    hazard_text = (SKELETONS_DIR / "hazard.md").read_text()
    (tmp_path / "HAZ-001.md").write_text(
        _with_edges(hazard_text, [("arises_from", f"{LOCAL}/SIT-001")])
    )
    situation(tmp_path, "SIT-001", "HAZ-001")
    lines = findings(validate(tmp_path), "cyclic-arises_from")
    assert len(lines) == 1, lines
    assert "HAZ-001" in lines[0] and "SIT-001" in lines[0], lines


@pytest.mark.trace("FR-304-AC-3")
def test_a_three_document_cycle_is_reported_once(tmp_path):
    hazard_text = (SKELETONS_DIR / "hazard.md").read_text()
    (tmp_path / "HAZ-001.md").write_text(
        _with_edges(hazard_text, [("arises_from", f"{LOCAL}/HARM-001")])
    )
    situation(tmp_path, "SIT-001", "HAZ-001")
    harm(tmp_path, "HARM-001", "SIT-001")
    assert len(findings(validate(tmp_path), "cyclic-arises_from")) == 1


@pytest.mark.trace("FR-303-AC-5")
def test_a_phase_only_in_the_body_is_not_selected_by_the_relation(tmp_path):
    estimate(tmp_path, "EST-001", "post_control")
    assert (
        len(findings(validate(tmp_path), "post-control-estimate-without-decision")) == 1
    )
    path = tmp_path / "EST-001.md"
    text = path.read_text().replace("phase: post_control\n", "", 1)
    path.write_text(
        text.replace("## Judgement\n", "## Judgement\n\nphase: post_control\n", 1)
    )
    result = validate(tmp_path)
    assert findings(result, "post-control-estimate-without-decision") == []


@pytest.mark.trace("FR-303-AC-5")
def test_the_phase_selector_is_declared_vocabulary_in_a_bundle_with_no_estimate(
    tmp_path,
):
    hazard(tmp_path)
    advisories = findings(validate(tmp_path), "undeclared-relation-vocabulary")
    assert not [line for line in advisories if "'phase'" in line], advisories


@pytest.mark.trace("FR-205-AC-3")
def test_a_satisfied_control_with_no_verifies_edge_raises_no_missing_verification(
    tmp_path,
):
    control(tmp_path)
    requirement(tmp_path, "FR-901", "fr", "satisfies", f"{LOCAL}/CTRL-001")
    result = validate(tmp_path)
    assert result.returncode == 0, result.stderr
    assert not [x for x in result.stderr.splitlines() if "verif" in x.lower()]


@pytest.mark.trace("FR-304-AC-4")
def test_an_acyclic_chain_yields_no_cycle_finding(tmp_path):
    _write(tmp_path, "failure_mode", SKELETONS_DIR, "FM-001", "FM-001")
    _write(
        tmp_path,
        "hazard",
        SKELETONS_DIR,
        "HAZ-001",
        "HAZ-001",
        [("arises_from", f"{LOCAL}/FM-001")],
    )
    situation(tmp_path, "SIT-001", "HAZ-001")
    harm(tmp_path, "HARM-001", "SIT-001")
    assert findings(validate(tmp_path), "cyclic-arises_from") == []


# ── FR-302: control completeness, scoped by `when_any` (quire-rs FR-058) ─────


def risk_control(root, cid="CTRL-001", *mitigates):
    text = (_module("spec_objects_security") / "skeletons" / "control.md").read_text()
    text = text.replace("CTRL-001", cid)
    pairs = [("mitigates", t) for t in mitigates]
    (root / f"{cid}.md").write_text(_with_edges(text, pairs))


def implemented_and_verified(
    root, cid="CTRL-001", *, implemented=True, impl_verified=True, eff_verified=True
):
    if implemented:
        requirement(root, "FR-901", "fr", "satisfies", f"{LOCAL}/{cid}")
    if impl_verified:
        requirement(root, "IT-901", "it", "verifies_implementation", f"{LOCAL}/{cid}")
    if eff_verified:
        requirement(root, "TC-901", "tc", "verifies_effectiveness", f"{LOCAL}/{cid}")


IMPL_CHECK = "control-without-implementation-verification"
EFF_CHECK = "control-without-effectiveness-verification"
CONTROL_CHECKS = ("control-without-requirement", IMPL_CHECK, EFF_CHECK)


def _control_relations() -> dict:
    manifest = yaml.safe_load((PACKAGE_ROOT / "manifest.yaml").read_text())
    return {
        r["name"]: r
        for r in manifest["traceability"]["required_relations"]
        if r.get("from") == "control"
    }


SCOPE = [
    {"verb": "mitigates", "direction": "outgoing", "other": ["hazard", "failure_mode"]},
    {"verb": "assumes", "direction": "incoming", "other": ["risk_estimate"]},
]


@pytest.mark.trace("FR-302-AC-1")
def test_the_control_relations_declare_the_specified_shape_and_scope():
    relations = _control_relations()
    assert set(relations) == {
        "control-has-requirement",
        "control-has-implementation-verification",
        "control-has-effectiveness-verification",
    }
    requirement_rel = relations["control-has-requirement"]
    impl_rel = relations["control-has-implementation-verification"]
    eff_rel = relations["control-has-effectiveness-verification"]
    assert requirement_rel["edges"] == ["satisfies"]
    assert requirement_rel["to"] == ["FR", "NFR"]
    assert requirement_rel["direction"] == "incoming"
    assert requirement_rel["check"] == "control-without-requirement"
    for rel, verb, check in (
        (impl_rel, "verifies_implementation", IMPL_CHECK),
        (eff_rel, "verifies_effectiveness", EFF_CHECK),
    ):
        assert rel["edges"] == [verb]
        assert rel["to"] == []
        assert rel["direction"] == "incoming"
        assert rel["check"] == check
        assert rel["when_any"] == SCOPE
    assert requirement_rel["when_any"] == SCOPE


@pytest.mark.trace("FR-302-AC-1", "FR-302-AC-2")
def test_an_implemented_and_verified_risk_control_yields_no_finding(tmp_path):
    hazard(tmp_path)
    risk_control(tmp_path, "CTRL-001", "HAZ-001")
    implemented_and_verified(tmp_path)
    result = validate(tmp_path)
    assert result.returncode == 0, result.stderr
    for check in CONTROL_CHECKS:
        assert findings(result, check) == [], result.stderr


@pytest.mark.trace("FR-302-AC-1")
def test_a_control_mitigating_only_a_failure_mode_is_in_scope(tmp_path):
    _write(tmp_path, "failure_mode", SKELETONS_DIR, "FM-001", "FM-001")
    risk_control(tmp_path, "CTRL-001", f"{LOCAL}/FM-001")
    result = validate(tmp_path)
    for check in CONTROL_CHECKS:
        lines = findings(result, check)
        assert len(lines) == 1 and "CTRL-001" in lines[0], result.stderr


@pytest.mark.trace("FR-302-AC-1")
def test_a_verifies_edge_from_a_non_test_document_counts_as_verification(tmp_path):
    hazard(tmp_path)
    risk_control(tmp_path, "CTRL-001", "HAZ-001")
    requirement(tmp_path, "FR-901", "fr", "satisfies", f"{LOCAL}/CTRL-001")
    requirement(
        tmp_path, "NFR-901", "nfr", "verifies_implementation", f"{LOCAL}/CTRL-001"
    )
    requirement(
        tmp_path, "NFR-902", "nfr", "verifies_effectiveness", f"{LOCAL}/CTRL-001"
    )
    result = validate(tmp_path)
    for check in CONTROL_CHECKS:
        assert findings(result, check) == [], result.stderr


@pytest.mark.trace("FR-302-AC-3")
def test_each_missing_link_is_reported_once_by_its_own_check(tmp_path):
    hazard(tmp_path)
    risk_control(tmp_path, "CTRL-001", "HAZ-001")
    implemented_and_verified(tmp_path, implemented=False)
    result = validate(tmp_path)
    assert len(findings(result, "control-without-requirement")) == 1, result.stderr
    assert findings(result, IMPL_CHECK) == [], result.stderr
    assert findings(result, EFF_CHECK) == [], result.stderr
    other = tmp_path / "other"
    other.mkdir()
    hazard(other)
    risk_control(other, "CTRL-001", "HAZ-001")
    implemented_and_verified(other, impl_verified=False, eff_verified=False)
    result = validate(other)
    assert findings(result, "control-without-requirement") == [], result.stderr
    assert len(findings(result, IMPL_CHECK)) == 1, result.stderr
    assert len(findings(result, EFF_CHECK)) == 1, result.stderr


@pytest.mark.trace("FR-302-AC-3")
def test_implementation_and_effectiveness_verification_are_not_interchangeable(
    tmp_path,
):
    hazard(tmp_path)
    risk_control(tmp_path, "CTRL-001", "HAZ-001")
    implemented_and_verified(tmp_path, eff_verified=False)
    result = validate(tmp_path)
    assert findings(result, IMPL_CHECK) == [], result.stderr
    assert len(findings(result, EFF_CHECK)) == 1, result.stderr
    other = tmp_path / "other"
    other.mkdir()
    hazard(other)
    risk_control(other, "CTRL-001", "HAZ-001")
    implemented_and_verified(other, impl_verified=False)
    result = validate(other)
    assert len(findings(result, IMPL_CHECK)) == 1, result.stderr
    assert findings(result, EFF_CHECK) == [], result.stderr


@pytest.mark.trace("FR-302-AC-4")
@pytest.mark.parametrize(
    "verb,check",
    [
        ("verifies_implementation", IMPL_CHECK),
        ("verifies_effectiveness", EFF_CHECK),
    ],
)
def test_a_non_test_document_verifying_edge_satisfies_the_matching_check(
    tmp_path, verb, check
):
    hazard(tmp_path)
    risk_control(tmp_path, "CTRL-001", "HAZ-001")
    requirement(tmp_path, "FR-901", "fr", "satisfies", f"{LOCAL}/CTRL-001")
    # An NFR stands in for a retained-evidence record: no record type exists
    # yet, and the relation reads the edge, not the source kind (empty `to`).
    requirement(tmp_path, "NFR-901", "nfr", verb, f"{LOCAL}/CTRL-001")
    result = validate(tmp_path)
    assert findings(result, check) == [], result.stderr
    other = IMPL_CHECK if check == EFF_CHECK else EFF_CHECK
    assert len(findings(result, other)) == 1, result.stderr


@pytest.mark.trace("FR-205-AC-2")
def test_the_verification_verbs_draw_no_disallowed_edge_type(tmp_path):
    control(tmp_path)
    requirement(
        tmp_path, "IT-901", "it", "verifies_implementation", f"{LOCAL}/CTRL-001"
    )
    requirement(tmp_path, "TC-901", "tc", "verifies_effectiveness", f"{LOCAL}/CTRL-001")
    requirement(
        tmp_path, "NFR-901", "nfr", "verifies_implementation", f"{LOCAL}/CTRL-001"
    )
    result = validate(tmp_path, "--strict")
    assert "disallowed-edge-type" not in result.stderr, result.stderr


@pytest.mark.trace("FR-302-AC-9")
def test_the_shared_verifies_verb_satisfies_neither_verification_check(tmp_path):
    hazard(tmp_path)
    risk_control(tmp_path, "CTRL-001", "HAZ-001")
    requirement(tmp_path, "FR-901", "fr", "satisfies", f"{LOCAL}/CTRL-001")
    requirement(tmp_path, "IT-901", "it", "verifies", f"{LOCAL}/CTRL-001")
    result = validate(tmp_path)
    assert len(findings(result, IMPL_CHECK)) == 1, result.stderr
    assert len(findings(result, EFF_CHECK)) == 1, result.stderr


@pytest.mark.trace("FR-302-AC-5")
def test_a_control_assumed_by_an_estimate_is_reported_without_mitigating(tmp_path):
    hazard(tmp_path)
    situation(tmp_path, "SIT-001", "HAZ-001")
    control(tmp_path)
    estimate(tmp_path, "EST-001", estimates=["SIT-001"], assumes=["CTRL-001"])
    result = validate(tmp_path)
    for check in CONTROL_CHECKS:
        lines = findings(result, check)
        assert len(lines) == 1 and "CTRL-001" in lines[0], result.stderr


@pytest.mark.trace("FR-302-AC-6", "FR-205-AC-3")
def test_an_unrelated_security_control_is_not_reported(tmp_path):
    control(tmp_path)
    requirement(tmp_path, "FR-901", "fr", "satisfies", f"{LOCAL}/CTRL-001")
    result = validate(tmp_path)
    for check in CONTROL_CHECKS:
        assert findings(result, check) == [], result.stderr


@pytest.mark.trace("FR-302-AC-7")
def test_a_verification_recording_a_failing_result_still_satisfies_the_relation(
    tmp_path,
):
    hazard(tmp_path)
    risk_control(tmp_path, "CTRL-001", "HAZ-001")
    requirement(tmp_path, "FR-901", "fr", "satisfies", f"{LOCAL}/CTRL-001")
    requirement(tmp_path, "TC-901", "tc", "verifies_effectiveness", f"{LOCAL}/CTRL-001")
    requirement(
        tmp_path, "IT-901", "it", "verifies_implementation", f"{LOCAL}/CTRL-001"
    )
    path = tmp_path / "TC-901.md"
    path.write_text(
        path.read_text().replace("type: TC\n", "type: TC\nstatus: failed\n", 1)
    )
    assert "status: failed" in path.read_text().split("---")[1]
    result = validate(tmp_path)
    for check in CONTROL_CHECKS:
        assert findings(result, check) == [], result.stderr
    # The failing result draws no finding on either verifying document.
    named = [
        line
        for line in result.stderr.splitlines()
        if "TC-901" in line or "IT-901" in line
    ]
    assert named == [], named
    manifest = yaml.safe_load((PACKAGE_ROOT / "manifest.yaml").read_text())
    # No relation, from either side, selects on a result. `tension` alone
    # selects on `status`, its own authored disposition.
    selecting_on_a_result = {
        relation["from"]
        for relation in manifest["traceability"]["required_relations"]
        if relation.get("where", {}).get("field")
        in {"status", "result", "passed", "verified", "effective"}
    }
    assert selecting_on_a_result == {"tension"}, selecting_on_a_result
    # Nor do the control relations or the plan's verification table record one.
    plan_type = next(
        t for t in manifest["object_types"] if t["name"] == "risk_management_plan"
    )
    plan_tables = plan_type["body_extraction"]["yield_pattern"]["match"]
    names = set()

    def walk(node):
        if isinstance(node, dict):
            for key, value in node.items():
                names.add(key.lower())
                if key in ("field", "fields", "columns"):
                    values = [value] if isinstance(value, str) else value
                    names.update(v.lower() for v in values)
                walk(value)
        elif isinstance(node, list):
            for item in node:
                walk(item)

    walk(list(_control_relations().values()))
    walk(plan_tables["control_verification"])
    assert {"when_any", "applies to"} <= names, names
    assert not names & {"status", "result", "passed", "verified", "effective"}


def _skeleton(module, name, new_id, old_id, root, edges=()):
    text = (_module(module) / "skeletons" / f"{name}.md").read_text()
    text = re.sub(r"\[([^\]]+)\]\((?:\.\./|\./)[^)]*\)", r"\1", text)
    (root / f"{new_id}.md").write_text(_with_edges(text.replace(old_id, new_id), edges))


@pytest.mark.trace("TC-113", "FR-010-AC-5")
def test_a_hazard_may_arise_from_each_cause_type(tmp_path):
    causes = ("SOUP-001", "THREAT-001", "VULN-001", "CTRL-001")
    names = ("soup_record", "threat", "vulnerability", "control")
    for name, cid in zip(names, causes):
        _skeleton("spec_objects_security", name, cid, cid, tmp_path)
    _write(tmp_path, "failure_mode", SKELETONS_DIR, "FM-001", "FM-001")
    _write(
        tmp_path,
        "hazard",
        SKELETONS_DIR,
        "HAZ-001",
        "HAZ-001",
        [("arises_from", t) for t in ("FM-001", *causes)],
    )
    clean_of_edge_errors(validate(tmp_path))


def _failure_mode_to_part(root, target):
    _skeleton(
        "spec_objects_architecture", "part", "scoring_engine", "scoring_engine", root
    )
    _write(
        root,
        "failure_mode",
        SKELETONS_DIR,
        "FM-001",
        "FM-001",
        [("references", target)],
    )


@pytest.mark.trace("TC-114", "FR-010-AC-2")
def test_a_failure_mode_may_reference_a_part(tmp_path):
    _failure_mode_to_part(tmp_path, "scoring_engine")
    clean_of_edge_errors(validate(tmp_path))


@pytest.mark.trace("TC-114", "FR-010-AC-2")
def test_a_failure_mode_reference_to_an_undeclared_part_is_dangling(tmp_path):
    _failure_mode_to_part(tmp_path, "no_such_part")
    result = validate(tmp_path, "--strict")
    assert result.returncode != 0, result.stderr
    line = next(iter(findings(result, "dangling-reference")), "")
    assert "FM-001.md" in line and "no_such_part" in line, line


@pytest.mark.trace("TC-115", "FR-010-AC-6")
def test_a_hazard_with_no_cause_edge_has_no_edge_diagnostic(tmp_path):
    hazard(tmp_path)
    clean_of_edge_errors(validate(tmp_path))


# ── NFR-300: the same bundle yields the same findings on every run ──────────


def _bundle_breaking_every_relation(root):
    """Several records that each miss a link, so every relation of the manifest
    fires, most of them more than once, beside two separate cycles."""
    for n in ("001", "002"):
        hazard(root, f"HAZ-{n}")
        _write(root, "failure_mode", SKELETONS_DIR, f"FM-{n}", "FM-001")
        situation(root, f"SIT-{n}")
        control(root, f"CTRL-{n}")
        estimate(root, f"EST-{n}", assumes=[f"CTRL-{n}"])
        estimate(root, f"EST-1{n[1:]}")  # post-control, assuming nothing
        residual_risk(root, f"RR-{n}")
        benefit_risk(root, f"BR-{n}")
        evaluation(root, f"ORE-{n}")
        plan(root, f"RMP-{n}")
        review(root, f"RMR-{n}")
        nfr = (_module("spec_artifacts_iso") / "skeletons" / "nfr.md").read_text()
        nfr = re.sub(
            r"^quality_attribute: .*$", "quality_attribute: safety", nfr, flags=re.M
        )
        nfr = re.sub(r"^relationships:\n(?:  .*\n)+", "", nfr, count=1, flags=re.M)
        (root / f"NFR-9{n[1:]}.md").write_text(nfr.replace("NFR-001", f"NFR-9{n[1:]}"))
    tension = (SKELETONS_DIR / "tension.md").read_text()
    for tid, status in (("TEN-001", "open"), ("TEN-002", "resolved-by-design")):
        text = tension.replace("TEN-001", tid)
        text = text.replace("status: open", f"status: {status}")
        (root / f"{tid}.md").write_text(text)
    for n in ("003", "004"):
        situation(root, f"SIT-{n}", f"HARM-{n}")
        harm(root, f"HARM-{n}", f"SIT-{n}")


@pytest.mark.trace("NFR-300-M-4")
def test_repeated_runs_over_one_bundle_yield_identical_findings(tmp_path):
    _bundle_breaking_every_relation(tmp_path)
    manifest = yaml.safe_load((PACKAGE_ROOT / "manifest.yaml").read_text())
    relations = manifest["traceability"]["required_relations"]
    checks = [r["check"] for r in relations] + ["cyclic-arises_from"]

    first = validate(tmp_path)
    # A run that reports nothing is trivially repeatable.
    silent = [check for check in checks if not findings(first, check)]
    assert silent == [], first.stderr
    # Each run is a new process, so an order taken from a hash map would vary.
    for _ in range(4):
        again = validate(tmp_path)
        assert (again.returncode, again.stdout, again.stderr) == (
            first.returncode,
            first.stdout,
            first.stderr,
        )
