---
id: FR-020
title: "RoleSpec archetype: a role as typed tables of metrics, objectives, rules and evaluations"
type: FR
relationships:
  - target: "ix://agent-ix/spec-artifacts-process/US-004"
    type: "satisfies"
  - target: "ix://agent-ix/spec-artifacts-process/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/spec-artifacts-process/FR-009"
    type: "depends_on"
  - target: "ix://agent-ix/spec-artifacts-process/FR-011"
    type: "depends_on"
  - target: "ix://agent-ix/spec-artifacts-process/FR-012"
    type: "depends_on"
---
# FR-020: RoleSpec archetype: a role as typed tables of metrics, objectives, rules and evaluations

## Description

The module SHALL declare the artifact type `RoleSpec` so that a role spec validates under `quire validate`. A role spec says what a role is for, which behavior it requires or forbids, and how each statement is reviewed. It says nothing about whether a person or an agent fills the role. A sales lead reviewed by a manager once a quarter against a rubric and an automated role checked every few hours from system records are both role specs; the difference sits in the values an org writes, not in the type.

The structure is generic, with sensible defaults that an org or an integration can extend. Evidence sources and cadences ship a default list, and an org adds its own values as `<namespace>:<value>`, for example `acme:call-recording`. A reviewer is any role or unit. An org or an integration that wants a closed list, such as only its own reviewers, adds that check in its own repository ([FR-022](./FR-022-rolespec-lint-ownership.md)).

This requirement covers the document shape and the checks that read one row or one field. Checks that relate rows to each other are [FR-021](./FR-021-rolespec-trace-and-cross-row-checks.md). Rubrics that judgement evaluations cite are [FR-023](./FR-023-rubric-archetype.md).

## Inputs

- A Markdown file with `type: RoleSpec`.

## Outputs

- Frontmatter members: `id` (the role's rule prefix, for example `CSL`), `role`, an optional `unit` (the unit the role sits in), `version` (a positive integer) and `relationships`.
- Four required sections, each a table with a stable id column: `Metrics`, `Objectives`, `Rules`, `Evaluations`.
- A template for `RoleSpec` (FR-012) and a frontmatter schema.

## Behavior

- The `RoleSpec` frontmatter schema SHALL require `id`, `role`, `version` and `type`, and SHALL accept `unit` as a non-empty string.
- The `RoleSpec` frontmatter schema SHALL accept `id` only as an upper-case prefix of 2 to 6 letters.
- The `RoleSpec` frontmatter schema SHALL accept `version` only as an integer of at least 1.
- The `RoleSpec` manifest entry SHALL declare `allowed_links` of `satisfies` and `depends_on`, and the module SHALL register `satisfies` in its `edge_types`.
- The `RoleSpec` archetype SHALL accept sections other than the four tables, such as `Purpose`. The archetype asserts nothing about those sections.
- The `RoleSpec` archetype SHALL require the four tables, each with exactly these columns in order:
  - `Metrics`: `ID`, `Name`, `Evidence source`, `Query`, `Unit`, `Target`, `Direction`.
  - `Objectives`: `ID`, `Objective`, `Metrics`.
  - `Rules`: `ID`, `Rule`, `Objective`, `Class`, `Source`.
  - `Evaluations`: `ID`, `Rule`, `Evidence source`, `Trigger`, `Method`, `Query or rubric`, `Reviewer`, `Comparator`, `Value`, `Unit`, `Cadence`.
- Each table SHALL require at least one row.
- Row ids SHALL match, with the frontmatter `id` interpolated as the prefix: metrics `^<id>-M\d{2}$`, objectives `^<id>-O\d{2}$`, rules `^<id>-R\d{2}$`, evaluations `^<id>-R\d{2}-E\d+$`. An id whose prefix differs from the frontmatter `id` fails.
- An extension value SHALL be written `<namespace>:<value>`, each part a lower-case slug.
- The `Evidence source` columns (metrics and evaluations) SHALL accept `document`, `meeting`, `system-record`, `metric`, `survey`, `feedback`, `observation`, `self-assessment` or an extension value.
- The `Cadence` column SHALL accept `daily`, `weekly`, `monthly`, `quarterly` or `yearly`, an ISO 8601 duration such as `PT3H`, an RFC 5545 recurrence rule such as `FREQ=MONTHLY;BYMONTHDAY=1`, or an extension value. The duration and recurrence forms are the ones business schedules use.
- The `Reviewer` column SHALL accept a role or unit written as a lower-case slug, a slug with a namespace, or an `ix://` reference. It never names a tool.
- `Direction` SHALL accept only `higher` or `lower`. `Method` SHALL accept only `deterministic` or `judgement`. `Comparator` SHALL accept only `<`, `<=`, `=`, `>=` or `>`.
- A query reference names a query in the system that holds the evidence, written as `<source>.<name>` with a lower-case `<source>` and a lower-case snake_case `<name>`, for example `helpdesk.first_response_p90`. The `RoleSpec` archetype SHALL assert the pattern `^[a-z][a-z0-9-]*\.[a-z][a-z0-9_]*$` for every query reference. Whether the query exists is the reading tool's check, not this module's.
- The `Query` column of a metric MAY be empty; when present it SHALL be a query reference.
- The `Target` column of a metric and the `Trigger` column of an evaluation MAY be empty. A trigger is free text that says when a rule applies; an empty trigger means it always applies.
- The `Value` column SHALL hold a number.
- The `Unit` column SHALL be non-empty, so a threshold is always comparator, value and unit.
- The `RoleSpec` record schema SHALL apply the following to each evaluation row and report the failures in the same run as the shape checks: for a `deterministic` row, `Query or rubric` is a query reference; for a `judgement` row, `Query or rubric` has the form `<rubric>@<version>#<check-slug>`.
- The vocabularies and patterns SHALL be declared once in the archetype's schema and once in the manifest, and mirrored by no other declaration in the module.
- The module SHALL ship `RoleSpec` as a validated archetype in `manifest.yaml`, with a schema for the emitted record projected from the TypeSpec source (FR-009) and an entry in the markdown mapping (FR-011) with role `definition`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-020-AC-1 | A complete role spec with all four tables validates; removing the `Evaluations` table, any required column, or `version` fails with a diagnostic naming the missing element. | Test |
| FR-020-AC-2 | An evaluation with an evidence source that is neither a default nor an extension value, a cadence that is neither a default, a duration, a recurrence rule nor an extension value, or a method other than `deterministic` or `judgement` fails, each naming the offending cell. A metric with such an evidence source or a direction other than `higher` or `lower` fails. | Test |
| FR-020-AC-3 | A deterministic evaluation whose `Query or rubric` is empty, is a rubric reference or is free text, and a judgement evaluation whose `Query or rubric` is not of the form `<rubric>@<version>#<check-slug>`, each fail. A metric whose `Query` is free text fails. | Test |
| FR-020-AC-4 | A role spec whose evidence source and cadence are extension values such as `example-org:call-recording`, and whose cadences include a duration and a recurrence rule, validates. An extension value with an upper-case namespace fails naming the cell. | Test |
| FR-020-AC-5 | A row id whose prefix differs from the frontmatter `id`, or whose shape differs from its table's id pattern, fails naming the id. | Test |
| FR-020-AC-6 | A threshold with a comparator outside the five accepted, a non-numeric `Value`, or an empty `Unit` fails. | Test |
| FR-020-AC-7 | A `Reviewer` that is not a lower-case slug, a namespaced slug or an `ix://` reference, such as `Support Manager`, fails naming the cell. | Test |
| FR-020-AC-8 | `version: 0`, a non-integer `version`, and a lower-case or over-long `id` each fail naming the field. | Test |
| FR-020-AC-9 | Each vocabulary and pattern is declared once in the `RoleSpec` schema and once in the manifest; the mapping declares none of the same values. | Inspection |
| FR-020-AC-10 | The `RoleSpec` template validates, and a negative counterpart exists for each failing case above (FR-012). | Test |
| FR-020-AC-11 | A role spec carrying a `## Purpose` section in addition to the four tables validates. | Test |
| FR-020-AC-12 | The `RoleSpec` manifest entry declares `allowed_links` of exactly `satisfies` and `depends_on`, and `quire validate --strict` exits nonzero on a `RoleSpec` with any other relationship verb. Without `--strict` the engine reports the verb as a warning (quire-rs gap, SWM-248). | Test |
| FR-020-AC-13 | A metric with an empty `Target` or `Query` and an evaluation with an empty `Trigger` validate. | Test |

## Dependencies

- [FR-001](./FR-001-module-manifest-activates.md), [FR-009](./FR-009-emitted-json-schemas.md), [FR-011](./FR-011-markdown-record-mapping.md) and [FR-012](./FR-012-executable-templates.md) for the manifest, record schema, mapping and template mechanics.
