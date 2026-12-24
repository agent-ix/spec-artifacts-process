---
id: ROLE
role: role-name
unit: example-unit
version: 1
type: RoleSpec
relationships:
  - target: ix://example-org/example-kb/POL-001
    type: satisfies
---
<!-- RoleSpec authoring template (spec-artifacts-process, FR-020).

     One role per document. A role says what it is for, which behavior it
     requires or forbids, and how each statement is reviewed. It says nothing
     about whether a person or an agent fills it.

     Contract (manifest body_extraction asserts, validated by `quire validate`):
     - Frontmatter: `type: RoleSpec`; `id` is the role's rule prefix, 2 to 6
       upper-case letters; `role` is the role name; `version` is an integer >= 1;
       `unit` (optional) names the unit the role sits in. A consumer's history
       checks, such as a version bump on change, read `version` (FR-022).
     - Allowed relationship verbs: satisfies, depends_on.
     - REQUIRED (level 2), each a table with >= 1 row and these exact headers:
       Metrics:     ID | Name | Evidence source | Query | Unit | Target | Direction
       Objectives:  ID | Objective | Metrics
       Rules:       ID | Rule | Objective | Class | Source
       Evaluations: ID | Rule | Evidence source | Trigger | Method | Query or rubric | Reviewer | Comparator | Value | Unit | Cadence
     - Other sections (such as Purpose) are allowed and asserted by nothing.
     - Ids: <id>-M01, <id>-O01, <id>-R01, <id>-R01-E1.
     - Evidence source: document | meeting | system-record | metric | survey |
       feedback | observation | self-assessment, or your own <namespace>:<value>.
     - Cadence: daily | weekly | monthly | quarterly | yearly, an ISO 8601
       duration (PT3H), an RRULE (FREQ=MONTHLY;BYMONTHDAY=1), or your own
       <namespace>:<value>.
     - Reviewer: the role or unit that reviews, as a lower-case slug, a
       <namespace>:<slug> or an ix:// reference.
     - Direction: higher | lower. Method: deterministic | judgement.
       Comparator: < | <= | = | >= | >.
     - Query (optional) is a query reference `<source>.<name>`. Target and
       Trigger are optional.
     - deterministic: Query or rubric is a query reference.
     - judgement: Query or rubric is `<rubric>@<version>#<check-slug>`.
     - Every objective names a metric, every rule an objective, every evaluation
       a rule; an undefined id is a `dangling-trace-reference`. -->

# Role spec: role-name

## Purpose

What the role is for.

## Metrics

| ID | Name | Evidence source | Query | Unit | Target | Direction |
|----|------|-----------------|-------|------|--------|-----------|
| ROLE-M01 | Example metric | system-record | records.example_metric | days | 2 | lower |

## Objectives

| ID | Objective | Metrics |
|----|-----------|---------|
| ROLE-O01 | Example objective | ROLE-M01 |

## Rules

| ID | Rule | Objective | Class | Source |
|----|------|-----------|-------|--------|
| ROLE-R01 | The role SHALL do the example thing. | ROLE-O01 | example-class | Example review finding |

## Evaluations

| ID | Rule | Evidence source | Trigger | Method | Query or rubric | Reviewer | Comparator | Value | Unit | Cadence |
|----|------|-----------------|---------|--------|-----------------|----------|------------|-------|------|---------|
| ROLE-R01-E1 | ROLE-R01 | system-record | An example event occurs | deterministic | records.example_violations | role-manager | = | 0 | cases | monthly |
