---
id: csl
role: customer-support-lead
unit: customer-support
version: 2
type: RoleSpec
relationships:
  - target: ix://example-org/example-kb/POL-004
    type: satisfies
---
# Role spec: customer-support-lead

> Illustrative example. The role could be filled by a person or by an agent;
> nothing below depends on which. The `example-org:call-recording` evidence
> source and the `example-org:release-end` cadence show an org's own values
> beside the defaults.

## Purpose

The customer support lead makes sure every customer gets a timely answer and
that no issue is dropped between teams.

## Metrics

| ID | Name | Evidence source | Query | Unit | Target | Direction |
|---|---|---|---|---|---|---|
| csl-M01 | First response time, p90 | system-record | helpdesk.first_response_p90 | hours | 4 | lower |
| csl-M02 | Customer satisfaction score | survey | survey.csat_average | score |  | higher |

## Objectives

| ID | Objective | Metrics |
|---|---|---|
| csl-O01 | Customers get a timely first response | csl-M01 |
| csl-O02 | Customers are satisfied with how their issue was handled | csl-M02 |

## Rules

| ID | Rule | Objective | Class | Source |
|---|---|---|---|---|
| csl-R01 | Every new ticket SHALL receive a first response within one business day. | csl-O01 | slow-first-response | Customer complaints, first quarter review |
| csl-R02 | An issue the team cannot resolve SHALL be escalated to the owning team, and the customer told who now owns it. | csl-O02 | unowned-escalation | Escalations lost between teams |
| csl-R03 | A ticket waiting on the customer for seven days SHALL be followed up before it is closed. | csl-O01 | silent-closure | Tickets closed without a follow-up |
| csl-R04 | A priority-one incident SHALL be reported to the support manager within one hour. | csl-O02 | late-incident-report | Outage reported a day late |
| csl-R05 | A refund above the approval limit SHALL be approved by finance before it is issued. | csl-O02 | unapproved-refund | Audit finding |
| csl-R06 | Customer data SHALL be shared only through the approved support tools. | csl-O02 | data-outside-tools | Privacy review |

## Evaluations

| ID | Rule | Evidence source | Trigger | Method | Query or rubric | Reviewer | Comparator | Value | Unit | Cadence |
|---|---|---|---|---|---|---|---|---|---|---|
| csl-R01-E1 | csl-R01 | system-record | A ticket is opened | deterministic | helpdesk.tickets_without_first_response | support-manager | = | 0 | tickets | daily |
| csl-R02-E1 | csl-R02 | system-record | A ticket is escalated | deterministic | helpdesk.escalations_without_owner | support-manager | = | 0 | tickets | weekly |
| csl-R02-E2 | csl-R02 | example-org:call-recording | A ticket is escalated | judgement | support-quality@1#escalation-handled | support-manager | >= | 2 | score | monthly |
| csl-R03-E1 | csl-R03 | system-record |  | deterministic | helpdesk.closed_without_follow_up | support-manager | <= | 5 | tickets | FREQ=WEEKLY;BYDAY=MO |
| csl-R04-E1 | csl-R04 | document | A priority-one incident opens | deterministic | incidents.report_latency_max | operations | <= | 60 | minutes | P1D |
| csl-R05-E1 | csl-R05 | system-record | A refund is issued | deterministic | finance.refunds_without_approval | finance | = | 0 | refunds | quarterly |
| csl-R06-E1 | csl-R06 | system-record | Customer data leaves the helpdesk | deterministic | helpdesk.data_shared_outside_tools | security | = | 0 | events | example-org:release-end |
