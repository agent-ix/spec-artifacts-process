"""The RoleSpec and Rubric archetypes and their fixtures (FR-020 to FR-023).

Every negative fixture under `tests/fixtures/roles/invalid/` is one failing
case, so each case is checked for the cell, field or id that names it rather than
for a bare nonzero exit. The corpus fixtures under `tests/fixtures/roles/corpus/`
are whole repositories, because reference resolution and minting read a corpus.

The tests below exercise the public Quire commands for FR-021's parented
criteria, the unused-metric warning and id uniqueness. The module declares
the data model; Quire implements the checks.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
from pathlib import Path

import pytest
from conftest import PACKAGE_ROOT, SKELETONS_DIR, quire_validate

FIXTURES = PACKAGE_ROOT.parent / "tests" / "fixtures" / "roles"
VALID = FIXTURES / "valid"
INVALID = FIXTURES / "invalid"
CORPUS = FIXTURES / "corpus"

ROLE = VALID / "spec" / "roles" / "customer-support-lead.md"
RUBRIC = VALID / "spec" / "rubrics" / "support-quality.md"

EVALUATIONS = [
    "CSL-R01-E1",
    "CSL-R02-E1",
    "CSL-R02-E2",
    "CSL-R03-E1",
    "CSL-R04-E1",
    "CSL-R05-E1",
    "CSL-R06-E1",
]
RULES = [f"CSL-R0{n}" for n in range(1, 7)]
METRICS = ["CSL-M01", "CSL-M02"]


def validate(path: Path, scope: Path = INVALID) -> subprocess.CompletedProcess:
    return quire_validate(path, scope=scope)


def messages(result: subprocess.CompletedProcess, path: Path) -> list[str]:
    """The diagnostics of one document with its path removed.

    A fixture's file name can contain the cell under test, so a substring check
    on the whole line would hold whatever the diagnostic says.
    """
    prefix = f"{path}: "
    return [
        line[len(prefix) :]
        for line in result.stderr.splitlines()
        if line.startswith(prefix)
    ]


def fails_naming(name: str, needle: str | tuple[str, ...]) -> None:
    """The fixture fails, and one diagnostic carries every text in `needle`."""
    needles = (needle,) if isinstance(needle, str) else needle
    path = INVALID / f"{name}.md"
    result = validate(path)
    assert result.returncode != 0, result.stderr
    found = messages(result, path)
    assert found, result.stderr
    assert any(all(n in m for n in needles) for m in found), found


def validates(path: Path, scope: Path) -> None:
    result = validate(path, scope)
    assert result.returncode == 0, result.stderr
    assert messages(result, path) == [], result.stderr


def coverage(corpus: Path) -> dict:
    result = subprocess.run(
        [
            "quire",
            "coverage",
            "--scope",
            str(corpus),
            "--module",
            str(PACKAGE_ROOT),
            "--format",
            "json",
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    return json.loads(result.stdout)


def bundle(corpus: Path, *, strict: bool = False) -> subprocess.CompletedProcess:
    """`quire validate --okf` over a corpus: the run that resolves references."""
    strict_args = ["--strict"] if strict else []
    return subprocess.run(
        [
            "quire",
            "validate",
            *strict_args,
            "--okf",
            "--scope",
            str(corpus),
            "--module",
            str(PACKAGE_ROOT),
        ],
        capture_output=True,
        text=True,
        check=False,
    )


def matrix(corpus: Path) -> subprocess.CompletedProcess:
    """Run the public matrix JSON command over one consuming fixture."""
    return subprocess.run(
        [
            "quire",
            "matrix",
            "--scope",
            str(corpus),
            "--module",
            str(PACKAGE_ROOT),
            "--format",
            "json",
        ],
        capture_output=True,
        text=True,
        check=False,
    )


def valid_consumer(tmp_path: Path) -> Path:
    """Copy the valid RoleSpec bundle into an isolated consuming repository."""
    tmp_path.mkdir(parents=True, exist_ok=True)
    consumer = tmp_path / "consumer"
    shutil.copytree(VALID, consumer)
    return consumer


def dangling(corpus: Path) -> list[str]:
    return [
        line
        for line in bundle(corpus).stderr.splitlines()
        if "[dangling-trace-reference]" in line
    ]


def strict(path: Path, scope: Path) -> subprocess.CompletedProcess:
    return subprocess.run(
        [
            "quire",
            "validate",
            "--strict",
            "--module",
            str(PACKAGE_ROOT),
            "--scope",
            str(scope),
            str(path),
        ],
        capture_output=True,
        text=True,
        check=False,
    )


def manifest_type(manifest: dict, name: str) -> dict:
    return next(t for t in manifest["artifact_types"] if t["name"] == name)


# Each case: fixture name and the text the diagnostic must carry.
ROLE_SPEC_CASES: dict[str, list[tuple[str, str | tuple[str, ...]]]] = {
    "FR-020-AC-1": [
        ("missing-evaluations", "evaluations"),
        ("missing-metrics", "metrics"),
        ("missing-objectives", "objectives"),
        ("missing-rules", "rules"),
        ("missing-column", "Metrics"),
        ("metrics-missing-column", "Direction"),
        ("rules-missing-column", "Source"),
        ("evaluations-missing-column", "Cadence"),
        ("metrics-misordered-columns", "do not match asserted columns"),
        ("objectives-misordered-columns", "do not match asserted columns"),
        ("rules-misordered-columns", "do not match asserted columns"),
        ("evaluations-misordered-columns", "do not match asserted columns"),
        ("missing-version", "version"),
        ("missing-role", "role"),
        ("missing-id", '"id" is a required property'),
        ("empty-table", "at least 1"),
        ("empty-metrics", "at least 1"),
        ("empty-rules", "at least 1"),
        ("empty-evaluations", "at least 1"),
        ("metric-empty-name", ("CSL-M01", "'Name'")),
        ("metric-empty-unit", ("CSL-M01", "'Unit'")),
        ("objective-empty-objective", ("CSL-O01", "'Objective'")),
        ("rule-empty-rule", ("CSL-R01", "'Rule'")),
        ("rule-empty-objective", ("CSL-R01", "'Objective'")),
        ("rule-empty-class", ("CSL-R01", "'Class'")),
        ("rule-empty-source", ("CSL-R01", "'Source'")),
        ("evaluation-empty-rule", ("CSL-R06-E1", "'Rule'")),
    ],
    "FR-020-AC-2": [
        ("bad-eval-evidence-source", "telepathy"),
        ("bad-metric-evidence-source", "telepathy"),
        ("bad-direction", "sideways"),
        ("bad-cadence", "hourly"),
        ("bad-method", "heuristic"),
    ],
    "FR-020-AC-4": [("bad-namespace", "Example-Org:Calls")],
    "FR-020-AC-3": [
        ("deterministic-empty-query", ("CSL-R06-E1", "allOf/0/then")),
        ("deterministic-rubric-ref", ("CSL-R06-E1", "allOf/0/then")),
        ("deterministic-free-text", ("CSL-R06-E1", "allOf/0/then")),
        ("judgement-not-rubric-ref", ("CSL-R02-E2", "allOf/1/then/pattern")),
        ("free-text-metric-query", "p90 of latency"),
    ],
    "FR-020-AC-5": [
        ("metric-id-wrong-prefix", "OTHR-M02"),
        ("rule-id-bad-shape", "CSL-R6"),
        ("evaluation-id-bad-shape", "CSL-R06-X1"),
        ("objective-id-bad-shape", "CSL-M02"),
    ],
    "FR-020-AC-6": [
        ("bad-comparator", "'=='"),
        ("non-numeric-value", "'none'"),
        ("empty-unit", "'Unit'"),
    ],
    "FR-020-AC-7": [("bad-reviewer", "Support Manager")],
    "FR-020-AC-8": [
        ("version-zero", "version"),
        ("version-not-integer", "version"),
        ("id-lower-case", "at id"),
        ("id-too-long", "at id"),
    ],
    "FR-021-AC-4": [("objective-empty-metrics", "CSL-O02")],
}

RUBRIC_CASES: dict[str, list[tuple[str, str | tuple[str, ...]]]] = {
    "FR-023-AC-1": [
        ("rubric-missing-version", "version"),
        ("rubric-missing-id", '"id" is a required property'),
        ("rubric-missing-checks", "checks"),
        ("rubric-missing-column", "Scale"),
        ("rubric-empty-table", "at least 1"),
        ("rubric-empty-check", ("support-quality@1#escalation-handled", "'Check'")),
        ("rubric-empty-scale", ("support-quality@1#escalation-handled", "'Scale'")),
        ("rubric-bad-id", "at id"),
        ("rubric-version-zero", "version"),
    ],
    "FR-023-AC-2": [
        ("rubric-check-wrong-name", "other-quality@1#escalation-handled"),
        ("rubric-check-wrong-version", "support-quality@1#escalation-handled"),
        ("rubric-check-bad-slug", "support-quality@1#Escalation_Handled"),
    ],
}


def _params(cases, ac: str):
    return [pytest.param(n, needle, id=n) for n, needle in cases[ac]]


@pytest.mark.trace("FR-020-AC-1")
@pytest.mark.parametrize("name,needle", _params(ROLE_SPEC_CASES, "FR-020-AC-1"))
def test_missing_table_column_or_member_fails_naming_it(name: str, needle):
    fails_naming(name, needle)


@pytest.mark.trace("FR-020-AC-1", "FR-022-AC-4")
def test_the_example_role_spec_validates():
    validates(ROLE, VALID)


@pytest.mark.trace("FR-020-AC-13")
def test_a_metric_target_a_metric_query_and_a_trigger_may_be_left_empty():
    text = ROLE.read_text()
    assert (
        "| CSL-M02 | Customer satisfaction score | survey | survey.csat_average "
        "| score |  | higher |" in text
    )
    assert "| CSL-R03-E1 | CSL-R03 | system-record |  | deterministic |" in text
    validates(ROLE, VALID)


@pytest.mark.trace("FR-020-AC-2")
@pytest.mark.parametrize("name,needle", _params(ROLE_SPEC_CASES, "FR-020-AC-2"))
def test_a_value_outside_a_closed_enum_fails_naming_the_cell(name: str, needle):
    fails_naming(name, needle)


@pytest.mark.trace("FR-020-AC-3")
@pytest.mark.parametrize("name,needle", _params(ROLE_SPEC_CASES, "FR-020-AC-3"))
def test_query_references_and_rubric_references_are_checked_by_method(
    name: str, needle
):
    fails_naming(name, needle)


@pytest.mark.trace("FR-020-AC-4")
def test_an_org_extends_the_defaults_with_namespaced_values():
    text = ROLE.read_text()
    assert "| example-org:call-recording |" in text
    assert "| example-org:release-end |" in text
    assert "| FREQ=WEEKLY;BYDAY=MO |" in text and "| P1D |" in text
    validates(ROLE, VALID)


@pytest.mark.trace("FR-020-AC-4")
@pytest.mark.parametrize("name,needle", _params(ROLE_SPEC_CASES, "FR-020-AC-4"))
def test_a_malformed_namespaced_value_fails_naming_the_cell(name: str, needle):
    fails_naming(name, needle)


@pytest.mark.trace("FR-020-AC-11")
def test_a_role_spec_may_carry_a_purpose_section():
    text = ROLE.read_text()
    assert "\n## Purpose\n" in text
    validates(ROLE, VALID)


@pytest.mark.trace("FR-020-AC-12")
def test_the_role_spec_links_are_exactly_two_verbs_and_both_are_registered(manifest):
    assert manifest_type(manifest, "RoleSpec")["allowed_links"] == [
        "satisfies",
        "depends_on",
    ]
    assert {"satisfies", "depends_on"} <= set(manifest["edge_types"])


@pytest.mark.trace("FR-020-AC-12")
def test_another_relationship_verb_fails_under_strict_and_valid_specs_pass():
    # Without `--strict` the engine reports an unlisted verb as a warning
    # (`disallowed-edge-type`, exit 0); that is a quire-rs gap (SWM-248), so the
    # failure is pinned under `--strict`.
    path = INVALID / "bad-link-verb.md"
    result = strict(path, INVALID)
    assert result.returncode == 3, result.stderr
    assert any(
        str(path) in line
        and "[disallowed-edge-type]" in line
        and "'supersedes'" in line
        for line in result.stderr.splitlines()
    ), result.stderr
    ok = strict(ROLE, VALID)
    assert ok.returncode == 0, ok.stderr


@pytest.mark.trace("FR-020-AC-5")
@pytest.mark.parametrize("name,needle", _params(ROLE_SPEC_CASES, "FR-020-AC-5"))
def test_a_row_id_with_the_wrong_prefix_or_shape_fails_naming_the_id(name: str, needle):
    fails_naming(name, needle)


@pytest.mark.trace("FR-020-AC-6")
@pytest.mark.parametrize("name,needle", _params(ROLE_SPEC_CASES, "FR-020-AC-6"))
def test_a_threshold_is_a_known_comparator_a_number_and_a_unit(name: str, needle):
    fails_naming(name, needle)


@pytest.mark.trace("FR-020-AC-7")
@pytest.mark.parametrize("name,needle", _params(ROLE_SPEC_CASES, "FR-020-AC-7"))
def test_the_reviewer_is_a_role_or_unit_reference(name: str, needle):
    fails_naming(name, needle)


@pytest.mark.trace("FR-020-AC-8")
@pytest.mark.parametrize("name,needle", _params(ROLE_SPEC_CASES, "FR-020-AC-8"))
def test_version_and_id_have_their_declared_shape(name: str, needle):
    fails_naming(name, needle)


@pytest.mark.trace("FR-020-AC-10")
def test_the_role_spec_skeleton_validates():
    validates(SKELETONS_DIR / "RoleSpec.md", SKELETONS_DIR)


@pytest.mark.trace("FR-020-AC-10", "FR-023-AC-5")
def test_every_negative_fixture_is_one_declared_case():
    declared = {
        name
        for cases in (ROLE_SPEC_CASES, RUBRIC_CASES)
        for group in cases.values()
        for name, _ in group
    } | {"bad-link-verb", "rubric-bad-link-verb", "shape-and-record-defect"}
    assert {p.stem for p in INVALID.glob("*.md")} == declared


@pytest.mark.trace("FR-021-AC-4")
@pytest.mark.parametrize("name,needle", _params(ROLE_SPEC_CASES, "FR-021-AC-4"))
def test_an_objective_with_no_metric_fails_naming_the_objective(name: str, needle):
    fails_naming(name, needle)


@pytest.mark.trace("FR-021-AC-2")
def test_matrix_json_reports_a_rule_without_any_evaluation(tmp_path: Path):
    """Show an evaluation-free rule as a parent with no criterion.

    Assumptions:
        The consumer fixture is valid except that CSL-R06 has no evaluation.
    Criteria:
        Quire matrix JSON reports CSL-R06 with an empty criterion list.

    Trace: FR-021-AC-2
    """
    consumer = valid_consumer(tmp_path)
    role_spec = consumer / "spec" / "roles" / "customer-support-lead.md"
    source = role_spec.read_text()
    evaluation = (
        "| CSL-R06-E1 | CSL-R06 | system-record | "
        "Customer data leaves the helpdesk | deterministic | "
        "helpdesk.data_shared_outside_tools | security | = | 0 | events | "
        "example-org:release-end |"
    )
    assert source.count(evaluation) == 1
    role_spec.write_text(source.replace(evaluation + "\n", ""))

    result = matrix(consumer)

    assert result.returncode == 0, result.stderr
    report = json.loads(result.stdout)
    groups = report.get("parented_target_groups")
    assert isinstance(groups, list), report
    group = next(
        (
            item
            for item in groups
            if item.get("parent_target") == "role-rule"
            and item.get("parent_id") == "CSL-R06"
        ),
        None,
    )
    assert group is not None, report
    assert group.get("child_target") == "role-evaluation", group
    assert group.get("child_ids") == [], group


@pytest.mark.trace("FR-021-AC-5")
def test_unreferenced_metric_warns_without_changing_validation_status(
    tmp_path: Path,
):
    """Warn about a metric that no objective names without failing validation.

    Assumptions:
        CSL-M02 remains a declared metric but both objectives name CSL-M01.
    Criteria:
        Quire emits the unused-target warning naming CSL-M02 and exits zero.

    Trace: FR-021-AC-5
    """
    consumer = valid_consumer(tmp_path)
    role_spec = consumer / "spec" / "roles" / "customer-support-lead.md"
    source = role_spec.read_text()
    reference = (
        "| CSL-O02 | Customers are satisfied with how their issue was handled "
        "| CSL-M02 |"
    )
    assert source.count(reference) == 1
    role_spec.write_text(
        source.replace(reference, reference.replace("CSL-M02", "CSL-M01"))
    )

    result = matrix(consumer)

    assert result.returncode == 0, result.stderr
    assert "target-id-unreferenced" in result.stderr, result.stderr
    warning = next(
        (
            line
            for line in result.stderr.splitlines()
            if "target-id-unreferenced" in line and "CSL-M02" in line
        ),
        None,
    )
    assert warning is not None, result.stderr


@pytest.mark.trace("FR-021-AC-7")
def test_duplicate_id_in_one_role_spec_table_fails_naming_the_id(
    tmp_path: Path,
):
    """Reject duplicate metric ids within the same RoleSpec table.

    Assumptions:
        CSL-M01 and CSL-M02 are valid ids before the second id is changed.
    Criteria:
        Quire validation fails with a duplicate-id diagnostic naming CSL-M01.

    Trace: FR-021-AC-7
    """
    consumer = valid_consumer(tmp_path)
    role_spec = consumer / "spec" / "roles" / "customer-support-lead.md"
    source = role_spec.read_text()
    duplicate_row = "| CSL-M02 | Customer satisfaction score |"
    assert source.count(duplicate_row) == 1
    role_spec.write_text(
        source.replace(duplicate_row, duplicate_row.replace("CSL-M02", "CSL-M01"))
    )

    result = bundle(consumer)

    assert result.returncode != 0, result.stderr
    duplicate = next(
        (
            line
            for line in result.stderr.splitlines()
            if "CSL-M01" in line and "duplicate" in line.lower()
        ),
        None,
    )
    assert duplicate is not None, result.stderr


@pytest.mark.trace("FR-021-AC-1")
def test_the_trace_targets_are_declared_over_the_role_spec(manifest):
    targets = {t["name"]: t for t in manifest["traceability"]["trace_targets"]}
    sections = {
        "role-metric": "Metrics",
        "role-objective": "Objectives",
        "role-rule": "Rules",
        "role-evaluation": "Evaluations",
    }
    for name, section in sections.items():
        assert targets[name]["archetype"] == "RoleSpec"
        assert targets[name]["section"] == section
        assert targets[name]["id_column"] == "ID"
        assert {"tests/**", "tests_integration/**", "fixtures/**"} <= set(
            targets[name]["exclude"]
        )
    for name in ("role-metric", "role-objective", "role-rule"):
        assert targets[name]["evidence"] == "reference-only"
    assert "evidence" not in targets["role-evaluation"]


@pytest.mark.trace("FR-021-AC-1")
def test_the_example_spec_mints_every_evaluation_and_references_every_rule():
    report = coverage(VALID)
    assert [m["id"] for m in report["minted_targets"]] == EVALUATIONS
    referenced = {t for row in report["unbacked_rows"] for t in row["target_ids"]}
    assert set(RULES) <= referenced


@pytest.mark.trace("FR-021-AC-12")
def test_a_metric_is_never_a_criterion():
    report = coverage(VALID)
    ids = {m["id"] for m in report["minted_targets"]}
    assert not set(METRICS) & ids
    assert not {i for i in ids if re.search(r"-[OR]\d{2}$", i)}


@pytest.mark.trace("FR-021-AC-3")
@pytest.mark.parametrize(
    "case,referencing,missing",
    [
        ("dangling-rule", "CSL-R03-E1", "CSL-R09"),
        ("dangling-objective", "CSL-R02", "CSL-O09"),
        ("dangling-metric", "CSL-O02", "CSL-M07"),
    ],
)
def test_a_reference_to_an_undefined_row_dangles(
    case: str, referencing: str, missing: str
):
    found = dangling(CORPUS / case)
    assert len(found) == 1, found
    assert f"'{missing}'" in found[0] and f"row '{referencing}'" in found[0]
    assert bundle(CORPUS / case).returncode == 3


@pytest.mark.trace("FR-021-AC-8")
def test_a_role_spec_outside_spec_mints_nothing_and_still_validates_its_shape():
    corpus = CORPUS / "outside-spec"
    report = coverage(corpus)
    assert not report.get("minted_targets")
    assert report["totals"]["total"] == 0
    path = corpus / "roles" / "customer-support-lead.md"
    validates(path, corpus)


@pytest.mark.trace("FR-021-AC-10", "FR-023-AC-4")
@pytest.mark.parametrize(
    "case", ["rubric-missing", "rubric-version-stale", "rubric-slug-undefined"]
)
def test_a_rubric_reference_that_resolves_to_no_check_dangles(case: str):
    found = dangling(CORPUS / case)
    assert len(found) == 1, found
    assert "'support-quality@1#escalation-handled'" in found[0]
    assert "row 'CSL-R02-E2'" in found[0]
    assert bundle(CORPUS / case).returncode == 3


@pytest.mark.trace("FR-021-AC-10", "FR-023-AC-3")
def test_the_rubric_reference_in_the_example_spec_resolves():
    assert dangling(VALID) == []
    assert bundle(VALID).returncode == 0
    resolved = [
        row
        for row in coverage(VALID)["unbacked_rows"]
        if row["reference"] == "role-evaluation-rubric"
        and row["row_id"] == "CSL-R02-E2"
    ]
    assert (
        resolved and "support-quality@1#escalation-handled" in resolved[0]["target_ids"]
    )


@pytest.mark.trace("FR-022-AC-3")
def test_the_role_spec_documentation_names_the_version_field_for_consumers():
    text = (SKELETONS_DIR / "RoleSpec.md").read_text()
    assert "`version`" in text and "consumer" in text


@pytest.mark.trace("FR-022-AC-5")
def test_the_module_names_no_company_team_or_tool_in_its_role_types():
    """The role and rubric types carry no single business's vocabulary."""
    banned = ("dev-team", "ix-board", "minder", "team-retro", "relay-receipts")
    paths = [
        PACKAGE_ROOT / "manifest.yaml",
        PACKAGE_ROOT / "mappings.yaml",
        PACKAGE_ROOT / "semantic" / "main.tsp",
        SKELETONS_DIR / "RoleSpec.md",
        SKELETONS_DIR / "Rubric.md",
        *(PACKAGE_ROOT / "schemas").glob("*.json"),
        *FIXTURES.rglob("*.md"),
    ]
    found = [
        (path.name, word)
        for path in paths
        for word in banned
        if word in path.read_text()
    ]
    assert found == []


@pytest.mark.trace("FR-023-AC-1")
def test_the_fixture_rubric_validates():
    validates(RUBRIC, VALID)


@pytest.mark.trace("FR-023-AC-1")
@pytest.mark.parametrize("name,needle", _params(RUBRIC_CASES, "FR-023-AC-1"))
def test_a_rubric_missing_a_member_table_or_column_fails_naming_it(name: str, needle):
    fails_naming(name, needle)


@pytest.mark.trace("FR-023-AC-2")
@pytest.mark.parametrize("name,needle", _params(RUBRIC_CASES, "FR-023-AC-2"))
def test_a_check_id_must_carry_the_rubric_name_version_and_a_slug(name: str, needle):
    fails_naming(name, needle)


@pytest.mark.trace("FR-023-AC-4")
def test_a_rubric_version_bump_without_renumbering_its_checks_fails():
    # `rubric-check-wrong-version` is the fixture rubric at `version: 2` with its
    # check ids untouched.
    text = (INVALID / "rubric-check-wrong-version.md").read_text()
    assert "version: 2" in text and "support-quality@1#" in text
    fails_naming("rubric-check-wrong-version", "support-quality@1#escalation-handled")


@pytest.mark.trace("FR-023-AC-5")
def test_the_rubric_skeleton_validates():
    validates(SKELETONS_DIR / "Rubric.md", SKELETONS_DIR)


@pytest.mark.trace("FR-023-AC-5")
def test_another_relationship_verb_fails_a_rubric_under_strict():
    path = INVALID / "rubric-bad-link-verb.md"
    result = strict(path, INVALID)
    assert result.returncode == 3, result.stderr
    assert any(
        str(path) in line
        and "[disallowed-edge-type]" in line
        and "'supersedes'" in line
        for line in result.stderr.splitlines()
    ), result.stderr
    ok = strict(RUBRIC, VALID)
    assert ok.returncode == 0, ok.stderr


@pytest.mark.trace("FR-023-AC-1")
def test_the_rubric_manifest_entry_declares_its_check_target_and_links(manifest):
    entry = manifest_type(manifest, "Rubric")
    assert entry["allowed_links"] == ["satisfies", "depends_on"]
    targets = {t["name"]: t for t in manifest["traceability"]["trace_targets"]}
    check = targets["rubric-check"]
    assert (check["archetype"], check["section"], check["id_column"]) == (
        "Rubric",
        "Checks",
        "ID",
    )
    assert check["evidence"] == "reference-only"


@pytest.mark.trace("FR-021-AC-3")
def test_a_dangling_reference_is_an_error_by_module_declaration(manifest):
    assert manifest["grammar_severity"]["trace:dangling-trace-reference"] == "error"


def test_shape_and_record_defects_are_reported_in_two_passes():
    """The engine runs `record_validation` only after every `assert` passes, so a
    fixture with a bad cadence (assert) and a judgement row naming a query
    instead of a rubric check (record) reports only the cadence until it is
    fixed. FR-020 asks for one run; that is a
    quire-rs gap (SWM-248), pinned here so a change in the engine is noticed."""
    path = INVALID / "shape-and-record-defect.md"
    found = messages(validate(path), path)
    assert any("'Cadence'" in m for m in found), found
    assert not any("record-invalid" in m for m in found), found


def test_each_vocabulary_and_query_pattern_is_written_once_in_the_manifest():
    text = (PACKAGE_ROOT / "manifest.yaml").read_text()
    assert text.count("self-assessment") == 1
    assert text.count("quarterly|yearly") == 1
    assert text.count("[a-z][a-z0-9-]*\\.[a-z][a-z0-9_]*") == 1
