---
id: FR-021
title: "RoleSpec trace targets and cross-row integrity: rules, evaluations, objectives, metrics"
type: FR
relationships:
  - target: "ix://agent-ix/spec-artifacts-process/US-004"
    type: "satisfies"
  - target: "ix://agent-ix/spec-artifacts-process/FR-020"
    type: "depends_on"
  - target: "ix://agent-ix/spec-artifacts-process/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/spec-artifacts-process/FR-023"
    type: "depends_on"
---
# FR-021: RoleSpec trace targets and cross-row integrity: rules, evaluations, objectives, metrics

## Description

A rule is a requirement and an evaluation is its criterion. The module SHALL declare the `RoleSpec` ids as trace targets and the table cells that name them as document references, so that Quire's existing traceability computes the checks: a rule with no evaluation is unmeasured, an evaluation naming no rule is dangling, and a tool that measures an evaluation binds it by carrying its id as a trace tag, exactly as a test binds `FR-001-AC-1`. No role-spec-specific checker is written.

These are integrity checks that hold for any business. Policy checks that suit one way of working, such as requiring a metric's query to differ from every evaluation's query, or warning when a rule is only ever judged and never measured, are not this module's. An org or an integration that wants them adds them in its own repository ([FR-022](./FR-022-rolespec-lint-ownership.md)).

Where the engine cannot yet express a check, this requirement states the check and the gap is tracked against quire-rs (see the capability list below), not worked around in this module. The capabilities are tracked as SWM-247 (capabilities 1 and 2) and SWM-248 (capability 3).

## Behavior

Declared in `manifest.yaml` `traceability:`:

- Trace targets, archetype `RoleSpec`, excluding `tests/**`, `tests_integration/**` and `fixtures/**`: `role-metric` (section `Metrics`, id column `ID`), `role-objective` (`Objectives`), `role-rule` (`Rules`) and `role-evaluation` (`Evaluations`). Rule, objective and metric targets declare `evidence: reference-only`. A metric is a trace target but not a criterion: no test or query tag binds it, so `quire matrix` does not count a metric as untested and keeps it out of the criterion denominator. `role-evaluation` is the evidence-bearing criterion target, bound by the trace tags of whatever tool measures it.
- Document references, each resolving only to the named target, with a pattern admitting the `<PREFIX>-R01`, `<PREFIX>-R01-E1`, `<PREFIX>-M01` and `<PREFIX>-O01` shapes (the module's existing id patterns do not admit a letter-led number, so the `RoleSpec` references declare their own):
  - `Objectives.Metrics` to `role-metric`; `Rules.Objective` to `role-objective`; `Evaluations.Rule` to `role-rule`.
  - `Evaluations.Query or rubric` to `rubric-check` ([FR-023](./FR-023-rubric-archetype.md)), with a pattern that captures only the `<rubric>@<version>#<check-slug>` form, so a query reference in the same column is not read as a rubric reference.
- A reference to an undefined id SHALL report as the engine's `dangling-trace-reference` finding, naming the referencing row.

Checks, and where each is computed:

- Objective to metric: an objective whose `Metrics` cell is empty fails `quire validate` (the column is a required non-empty cell); one naming an undefined metric is a dangling reference.
- Rule to evaluation: a rule that no evaluation's `Rule` cell names is reported as unmeasured and fails. This needs the engine to treat a rule as the parent of the evaluations that reference it (capability 1 below).
- Evaluation to rule: an evaluation naming an undefined rule is a dangling reference and fails.
- Unused metric: a metric that no objective names is reported as a warning (capability 2).
- Duplicate ids within one role spec fail (capability 3, or the engine's duplicate-mint finding if it reports one for table-minted ids).
- Versioned rubric references: the shape is asserted by FR-020. Resolution is the dangling-reference check over the `rubric-check` target, whose ids carry the rubric version ([FR-023](./FR-023-rubric-archetype.md)); a reference to a missing rubric, a stale version or an undefined check slug is a dangling reference. This needs no engine capability.

Engine capabilities this module cannot supply and quire-rs would need:

1. Rule-parented criteria through a column: a criterion target that names the column holding its parent's id, so `quire matrix` groups rows by rule and reports a parent with no criterion. Today a criterion's parent is the document whose id prefixes it. Tracked as SWM-247.
2. Orphan check on a minted id class: a declaration that a target's ids must be referenced by at least one reference of a named kind, reported at warning severity. Tracked as SWM-247.
3. A uniqueness assert over a table's id column within one document (the module already records this as missing, see the `TC-024` note in the Test Matrix mapping). Tracked as SWM-248.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-021-AC-1 | The manifest declares `role-metric`, `role-objective`, `role-rule` and `role-evaluation` trace targets over a `RoleSpec` fixture, and `quire matrix --scope` over that fixture mints every rule and evaluation id of the example role spec. | Test |
| FR-021-AC-2 | `quire matrix --format json`, run in a consuming repository over a role spec containing a rule that no evaluation names, reports that rule with no criterion. Turning the report into a nonzero exit is the consumer's choice, not this module's. | Test |
| FR-021-AC-3 | An evaluation naming an undefined rule, an objective naming an undefined metric, and a rule naming an undefined objective each produce `dangling-trace-reference` naming the referencing id. | Test |
| FR-021-AC-4 | An objective whose `Metrics` cell is empty fails `quire validate`, naming the objective id. | Test |
| FR-021-AC-5 | A metric no objective names produces a warning and does not change the exit status. | Test |
| FR-021-AC-7 | Two rows with the same id in one table fail, naming the id. | Test |
| FR-021-AC-8 | A `RoleSpec` placed outside `spec/` produces no matrix rows, and `quire validate` over its path still validates its shape. | Test |
| FR-021-AC-9 | When the engine lacks a capability listed above, the corresponding check is absent from the module, no substitute parser exists in this repository, and the capability's ticket (SWM-247 or SWM-248) is linked from this requirement. | Inspection |
| FR-021-AC-10 | A judgement evaluation whose rubric reference is well formed but names a missing rubric, a version other than the rubric's `version`, or an undefined check slug produces `dangling-trace-reference` naming the evaluation id; a reference to a defined check validates. | Test |
| FR-021-AC-12 | `quire matrix --format json` over the fixture lists no metric id among untested criteria. | Test |

## Dependencies

- [FR-004](./FR-004-traceability-declaration.md), the traceability declaration this extends.
- [FR-020](./FR-020-rolespec-archetype.md), the tables whose ids and cells these declarations read.
- [FR-023](./FR-023-rubric-archetype.md), the `Rubric` archetype whose checks judgement evaluations cite.
- SWM-247 (quire-rs capabilities 1 and 2: rule-parented criteria, orphan check) and SWM-248 (capability 3: uniqueness assert).
- The checks here run only where a consuming repository installs this module.
