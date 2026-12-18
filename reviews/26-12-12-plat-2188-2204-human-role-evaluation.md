---
id: SR-967175026302197768900474181941935084898
title: "Code review — RoleSpec human-role evaluation (PR 203)"
type: SpecReview
analysis: code-review
scope: "agent-ix/spec-artifacts-process PR203 head 7dafb60 (git diff origin/main...HEAD); spec/functional/FR-020-rolespec-archetype.md, spec_artifacts_process/semantic/main.tsp, spec_artifacts_process/schemas/EvaluationCadence.json, spec_artifacts_process/schemas/EvaluationRow.json, spec_artifacts_process/schemas/EvaluatorKind.json, spec_artifacts_process/schemas/EvidenceSource.json, spec_artifacts_process/schemas/MetricRow.json, spec_artifacts_process/schemas/RoleSpecFields.json, spec_artifacts_process/manifest.yaml, spec_artifacts_process/skeletons/RoleSpec.md, spec_artifacts_process/examples/RoleSpec.record.json, tests/test_role_spec.py, tests/fixtures/roles/human/**, tests/fixtures/roles/invalid/deterministic-reviewer.md"
review_set: subset
relationships:
  - { target: "ix://agent-ix/spec-artifacts-process/FR-020", type: references }
  - { target: "ix://agent-ix/spec-artifacts-process/FR-021", type: references }
  - { target: "ix://agent-ix/spec-artifacts-process/FR-023", type: references }
---

# SR-967175026302197768900474181941935084898: Code review — RoleSpec human-role evaluation (PR 203)

## Summary

Tickets: PLAT-2188 (every role keeps an evaluation, human roles included, judged by a named reviewer and a rubric beside deterministic ones) and PLAT-2204 (allow unset metric targets; `monthly` and `quarterly` cadences). This review covers PR 203 at head 7dafb60 against origin/main 56578e3. The diff is YAML, JSON Schema, TypeSpec, one FR, one skeleton and Python tests. It used the Python lane and the file's own test idiom (plain functions with `pytest.mark.trace`).

The change does what it says. `reviewer`, `review`, `monthly` and `quarterly` are accepted, a `deterministic` row with `reviewer` fails on the intended branch, and `not set` validates as a metric target. The headline problem is old: to add four values, the change had to edit the same vocabulary in two to three code homes, because FR-020-AC-9 still fails (SR-913 FND-003, deferred to SWM-248). Two smaller gaps sit beside it. The hand-edited schema projection has not been checked by the only gate that can check it. The FR-020-AC-13 test passes even with the rubric deleted.

Evidence:

- `tests/test_role_spec.py`: 100 of 100 pass on quire 0.56.0 (engine 0.67.0). ruff and black are clean on the file.
- `test_role_spec.py`, `test_markdown_mappings.py`, `test_skeletons_and_roles.py` and `test_semantic_manifest.py` together: main gives 6 failed, 268 passed, 21 errors. The branch gives the same 6 failures and 21 errors and 270 passed. The extra two passes are the new AC-13 test and the new AC-7 case. Main was taken with `git archive origin/main`, which leaves the repo untouched. Every failure and error is the pre-existing `quire` wheel, semantic-core or `make build` environment gap. `test_the_golden_record_is_reproduced_exactly[RoleSpec]` passes with the updated `examples/RoleSpec.record.json`. Its line numbers moved by +5, which matches the 5 lines the skeleton comment grew.
- `quire matrix --strict` over the repo: FR-020-AC-13 is `tagged`. The one `untagged` criterion (FR-022-AC-1) is untagged on main too.
- I ran the human fixture by hand. Plain `quire validate` exits 0 with no document diagnostics. `quire matrix` shows `parent-children-all-match` for OFFL-R01 and OFFL-R02 and exits 0, which matches the FR-020 description's claim (the mechanism is pinned generically by the FR-021-AC-11 test). `quire validate --okf` exits 0, and with the rubric deleted it exits 3 with two `dangling-trace-reference` errors (see FND-003).

## Verdict

**FAIL**: one high finding (FND-001). The change extends vocabularies that already live in more than one place, and FR-020-AC-9 still fails on inspection. This duplication predates the change and was deferred under SWM-248. That deferral clears it only if it is an exception the owner approved explicitly, with an expiry condition (see Open questions). A reviewer cannot grant that exception.

The rest is sound:

- The TypeSpec and the hand-edited emitted JSON agree (see FND-002 for what is still unverified).
- `RoleSpecFields.json` is hand-authored (`HAND_AUTHORED` in `semantic/scripts/projection.mjs`), so editing it by hand is correct.
- The new negative fixture differs from `valid/spec/roles/minder.md` in exactly one cell (`evaluator` → `reviewer`) and fails on `allOf/0/then` naming MIND-R01-E1.
- The human fixture uses every new value in the right column.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | high | Adding each vocabulary value takes edits in several code homes, and FR-020-AC-9 ("declared once … mirrored by no other declaration") still fails. `review` went into the TypeSpec `EvidenceSource` enum and the manifest `&evidence_sources` anchor. `monthly` and `quarterly` went into the TypeSpec `EvaluationCadence` enum and the manifest `Cadence` column_choices. `reviewer` went into the TypeSpec `EvaluatorKind` enum, the TypeSpec `EvaluationRow` `@extension("allOf")` literal `#["director","team-retro","reviewer"]` (a second statement of the judgement subset in the same file) and the `RoleSpecFields.json` regex `(?:director\|team-retro\|reviewer)`. The skeleton comment restates all of them. This is SR-913 FND-003, deferred behind the SWM-248 schema-`$ref` engine capability. A removal phased behind a producer shipping something is still duplication, and this change adds four values to every copy. | spec_artifacts_process/manifest.yaml:781, spec_artifacts_process/manifest.yaml:830, spec_artifacts_process/semantic/main.tsp:685, spec_artifacts_process/semantic/main.tsp:707-708, spec_artifacts_process/semantic/main.tsp:725, spec_artifacts_process/semantic/main.tsp:777, spec_artifacts_process/schemas/RoleSpecFields.json:25, spec_artifacts_process/skeletons/RoleSpec.md:27-38 |
| FND-002 | medium | The projected schemas were edited by hand, and nothing has checked them against the emitter. `make schemas-check` is the only gate. It is local only (Makefile:72-75) and could not run without node_modules, and CI does not run it. My reading finds the edits consistent with what `@typespec/json-schema` emits from main.tsp: enum order, descriptions, the `allOf` literal and the `JSON.stringify(…, 2)` formatting all match. One thing has no in-repo precedent: the new doc comment on the enum member `review` is the first member-level doc in main.tsp, and the emitted `EvidenceSource.json` carries nothing for it. No test validates a mapped record that carries `reviewer`, `review`, `monthly` or `quarterly` against `RoleSpec.json`/`EvaluationRow.json`. The golden record has none of these values, and the skeleton-to-record test errors on main and branch alike. | spec_artifacts_process/schemas/EvidenceSource.json:13, spec_artifacts_process/schemas/EvaluatorKind.json:9, spec_artifacts_process/schemas/EvaluationCadence.json:11-12, spec_artifacts_process/schemas/EvaluationRow.json:104, spec_artifacts_process/semantic/main.tsp:684, Makefile:72-89 |
| FND-003 | medium | The FR-020-AC-13 test never loads the rubric. It calls plain `quire validate`, which does not resolve rubric references. With `human/spec/rubrics/rubric-office-lead.md` deleted, the same command still exits 0 with no diagnostics. Under `quire validate --okf` the same deletion exits 3 with two `dangling-trace-reference` errors for OFFL-R01-E1 and OFFL-R02-E1. So "judged … against a rubric" in the AC is not verified, and the rubric fixture is dead to the suite. | tests/test_role_spec.py:336, tests/fixtures/roles/human/spec/rubrics/rubric-office-lead.md |
| FND-004 | low | `not set` is a convention stated in three places that nothing declares or checks. It appears in the FR-020 description and Target bullet, in the main.tsp `MetricRow.target` doc (projected into MetricRow.json) and in the skeleton. `Target` is `NonEmptyText`, so `TBD`, `unset` or `n/a` validate the same way, and no schema or consumer can tell an undecided target from a decided one. PLAT-2204's "allow unset metric targets" is met by documentation only. | spec/functional/FR-020-rolespec-archetype.md:25, spec/functional/FR-020-rolespec-archetype.md:57, spec_artifacts_process/semantic/main.tsp:737, spec_artifacts_process/skeletons/RoleSpec.md:38 |
| FND-005 | low | PLAT-2188 asks for "a named reviewer". The change adds an anonymous kind, `reviewer`, and a RoleSpec has no field that says who reviews the holder. For `director` and `team-retro` the kind identifies one decider. For `reviewer` the decider depends on the holder ("such as their manager") and is resolved outside the spec, so nothing a validator or evaluator reads can name them. | spec_artifacts_process/semantic/main.tsp:720-726, spec/functional/FR-020-rolespec-archetype.md:25 |
| FND-006 | low | `tests/fixtures/roles/invalid/deterministic-reviewer.md` is a 56-line copy of `valid/spec/roles/minder.md` that differs in one cell. It differs from `deterministic-wrong-evaluator.md` only in `director` → `reviewer`, and both exercise the same regex branch (`allOf/0/then` requires the literal `evaluator`). One file per negative case is the repo's documented idiom (FR-012, FR-020-AC-10, enforced by `test_every_negative_fixture_is_one_declared_case`), so the low severity reflects that idiom. The same file already has a mutate-a-copy idiom in `valid_consumer` that would state the case as one cell. | tests/fixtures/roles/invalid/deterministic-reviewer.md:50, tests/test_role_spec.py:141-146, tests/test_role_spec.py:242 |
| FND-007 | low | The new test is a standalone function. `.agent/rules/writing_tests.md` says to group tests into classes with a suite docstring. The new test matches the rest of `test_role_spec.py`, which uses only functions. Its docstring has the scenario, Assumptions and Criteria, and it binds through `@pytest.mark.trace("FR-020-AC-13")`. | tests/test_role_spec.py:315-336, .agent/rules/writing_tests.md:7-9 |

## Check results

- **Duplication and Vendoring**: FND-001 and FND-006. Searched with `git grep` for `ix-board-metric`, `team-retro` and `weekly` across the repo, outside the fixtures. Every hit is listed in FND-001. No new file duplicates another repo's file. `RoleSpecFields.json` is hand-authored by design, so it is not a second projection, but it is a second statement of the evaluator subset.
- **Unasked-for ceremony**: none.
- **Test Standards**: FND-007. The new test has no database interaction and makes no `mocker` use (it needs none).
- **Mock Compliance**: no mocks in the change.
- **Completeness (source and test)**: no `TODO`/`FIXME`/`pass`/skip markers. The new test asserts real behavior through `validates()`, which checks exit 0 and an empty per-document diagnostic list. The cell-presence asserts guard the fixture's content.
- **Integrity**: no thresholds, warnings or pragmas changed.
- **Spec-Code Faithfulness**: FR-020's amended bullets (evidence source, cadence, evaluator, Target) match the manifest, TypeSpec and RoleSpecFields.json. `quire matrix --strict` finds FR-020-AC-13 tagged. FR-020-AC-2 and AC-7 are amended and still covered. AC-7's new "including `reviewer`" clause has its own fixture.
- **Code-Test Alignment**: the AC-13 docstring Criteria ("validates with no diagnostics") match the assertions. The AC wording "against a rubric" is not exercised (FND-003).
- **Edge Case & Logic Review**: no Python source changed. Not applicable.
- **Assurance context**: no `AssuranceProfile` under `spec/`. The ordinary rubric applied.
- **Gap analysis**: method was a manual comparison against the ticket intent given in the brief. Quoin `gap-analysis` is not installed here. The Linear tickets were not read; only their summaries in the brief were. Gaps are FND-004 and FND-005. The ticket's "beside deterministic ones" is allowed: a human role may still carry `deterministic` rows. An all-judgement human role gets FR-021's warning on every rule, and FR-020 now documents that.
- **Output validation**: `quoin write` is not on PATH here. The format follows `reviews/swm-245-code-review.md`, and the file was checked with `quire validate`.

## Open questions for the repo owner

1. Is SR-913 FND-003's deferral to SWM-248 an approved exception, with an expiry condition, for adding values to the duplicated RoleSpec vocabularies? If it is, FND-001 can be dispositioned `accepted-no-change` against it. If not, the vocabulary needs one home before new values land.
2. Should `not set` be a declared value (a pattern, or an enum alternative for `Target`) so that an evaluator can rely on it, or is a documented convention enough for PLAT-2204?
3. Does PLAT-2188's "named reviewer" mean the kind `reviewer`, or does a RoleSpec need to record who reviews the role holder (a person, or a role id)?
4. Should someone with node_modules run `make schemas-check` on this branch before merge (FND-002)?

## Dispositions

| ID | Disposition | Change |
|----|-------------|--------|
| FND-001 | accepted, no change | The owner approved the SR-913 FND-003 deferral as an exception on 2026-12-18. It expires when SWM-248 ships schema `$ref` support, and the vocabulary then moves to one home |
| FND-002 | fixed | On the owner's approval, `npm ci` ran in `semantic/` and `make schemas-check` reported the projection up to date (112 files), so the hand edits match the emitter |
| FND-003 | fixed | The AC-13 test also runs the `--okf` bundle over the human fixture and asserts exit 0 and no `dangling-trace-reference`. With the rubric file removed, the test fails |
| FND-004 | accepted, no change | The owner chose to keep `not set` as a documented convention (2026-12-18). Constraining `Target` would refuse targets existing role specs already use |
| FND-005 | accepted, no change | The owner chose the evaluator kind only (2026-12-18). Who holds `reviewer` is a Governance fact (the accountable role and its assignment), so the RoleSpec does not name a person |
| FND-006 | accepted, no change | One file per negative case is the repo's own rule |
| FND-007 | accepted, no change | The test matches the rest of the file, which uses functions only |

Gates after the fix round: `tests/test_role_spec.py` 100 passed with quire-cli
built from main (engine v0.67.0).

Fix-round verdict: **CONDITIONAL** until the owner answers FND-001, FND-004 and
FND-005 and the schemas check runs.

Owner answers (2026-12-18): FND-001, FND-004 and FND-005 accepted as recommended.
After rebasing on main: `make schemas-check` up to date (112 files) and
`tests/test_role_spec.py` 100 passed with quire-cli 0.55.0 (engine 0.66.1).

Final verdict: **PASS**.
