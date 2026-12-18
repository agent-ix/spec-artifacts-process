---
id: OFFL
role: office-lead
version: 1
type: RoleSpec
relationships:
  - target: ix://agent-ix/dev-team/FR-006
    type: satisfies
---
# Role spec: office lead

> Synthetic human role. A person holds it, so it is judged by a reviewer against
> a rubric at a monthly or quarterly review, and its metric target is not set
> yet rather than invented.

## Purpose

The office lead runs one office and keeps its team unblocked.

## Metrics

| ID | Name | Evidence source | Query | Unit | Target | Direction |
| --- | --- | --- | --- | --- | --- | --- |
| OFFL-M01 | Review score for explained decisions | review | review.decisions_explained_score | score | not set | higher |
| OFFL-M02 | Review score for unblocked team | review | review.team_unblocked_score | score | not set | higher |

## Objectives

| ID | Objective | Metrics |
| --- | --- | --- |
| OFFL-O01 | Decide openly and keep the team moving | OFFL-M01, OFFL-M02 |

## Rules

| ID | Rule | Objective | Class | Source |
| --- | --- | --- | --- | --- |
| OFFL-R01 | The lead SHALL explain each decision they take. | OFFL-O01 | governance | Office charter |
| OFFL-R02 | The lead SHALL clear or escalate each blocker the team raises. | OFFL-O01 | delivery | Office charter |

## Evaluations

| ID | Rule | Evidence source | Trigger | Method | Query or rubric | Evaluator | Comparator | Value | Unit | Cadence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| OFFL-R01-E1 | OFFL-R01 | review | review.quarterly_review_held | judgement | rubric-office-lead@1#decisions-explained | reviewer | >= | 1 | score | quarterly |
| OFFL-R02-E1 | OFFL-R02 | review | review.monthly_check_in_held | judgement | rubric-office-lead@1#team-unblocked | reviewer | >= | 1 | score | monthly |
