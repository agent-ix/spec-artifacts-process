---
id: CSL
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
| CSL-M01 | First response time, p90 | system-record | helpdesk.first_response_p90 | hours | 4 | lower |
| CSL-M02 | Customer satisfaction score | survey | survey.csat_average | score |  | higher |

## Objectives

| ID | Objective | Metrics |
|---|---|---|
| CSL-O01 | Customers get a timely first response | CSL-M01 |
| CSL-O02 | Customers are satisfied with how their issue was handled | CSL-M02 |

## Rules

| ID | Rule | Objective | Class | Source |
|---|---|---|---|---|
| CSL-R01 | Every new ticket SHALL receive a first response within one business day. | CSL-O01 | slow-first-response | Customer complaints, first quarter review |
| CSL-R02 | An issue the team cannot resolve SHALL be escalated to the owning team, and the customer told who now owns it. | CSL-O02 | unowned-escalation | Escalations lost between teams |
| CSL-R03 | A ticket waiting on the customer for seven days SHALL be followed up before it is closed. | CSL-O01 | silent-closure | Tickets closed without a follow-up |
| CSL-R04 | A priority-one incident SHALL be reported to the support manager within one hour. | CSL-O02 | late-incident-report | Outage reported a day late |
| CSL-R05 | A refund above the approval limit SHALL be approved by finance before it is issued. | CSL-O02 | unapproved-refund | Audit finding |
| CSL-R06 | Customer data SHALL be shared only through the approved support tools. | CSL-O02 | data-outside-tools | Privacy review |

## Evaluations

| ID | Rule | Evidence source | Trigger | Method | Query or rubric | Reviewer | Comparator | Value | Unit | Cadence |
|---|---|---|---|---|---|---|---|---|---|---|
| CSL-R01-E1 | CSL-R01 | system-record | A ticket is opened | deterministic | helpdesk.tickets_without_first_response | support-manager | = | 0 | tickets | daily |
| CSL-R02-E1 | CSL-R02 | system-record | A ticket is escalated | deterministic | helpdesk.escalations_without_owner | support-manager | = | 0 | tickets | weekly |
| CSL-R02-E2 | CSL-R02 | example-org:call-recording | A ticket is escalated | judgement | support-quality@1#escalation-handled | support-manager | >= | 2 | score | monthly |
| CSL-R03-E1 | CSL-R03 | system-record |  | deterministic | helpdesk.closed_without_follow_up | support-manager | <= | 5 | tickets | FREQ=WEEKLY;BYDAY=MO |
| CSL-R04-E1 | CSL-R04 | document | A priority-one incident opens | deterministic | incidents.report_latency_max | operations | <= | 60 | minutes | P1D |
| CSL-R05-E1 | CSL-R05 | system-record | A refund is issued | deterministic | finance.refunds_without_approval | finance | = | 0 | refunds | quarterly |
| CSL-R06-E1 | CSL-R06 | system-record | Customer data leaves the helpdesk | deterministic | helpdesk.data_shared_outside_tools | security | = | none | events | example-org:release-end |
