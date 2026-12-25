---
id: FR-029
title: "Evidence kinds: the shared list of what a clause can ask for"
type: FR
relationships:
  - target: "ix://agent-ix/quire-rs/FR-105"
    type: "implements"
  - target: "ix://agent-ix/spec-artifacts-process/FR-007"
    type: "references"
---
# FR-029: Evidence kinds: the shared list of what a clause can ask for

## Description

A clause pack can name the record types that prove a clause. It then has to change
for each new type, and it cannot accept a type of a module that its author does not
know. This module **SHALL** declare the `evidence_kinds` block that quire-rs
[FR-105](ix://agent-ix/quire-rs/FR-105) defines, as the shared list of kinds that
packs ask for and types provide.

| Kind | Facts |
|---|---|
| `approved-procedure` | `original`, `revision`, `approval`, `in_effect` |
| `completed-training` | `person`, `subject`, `completed`, `date` |
| `supplier-assessment` | `supplier`, `scope`, `method`, `decision`, `date`, `assessor` |
| `formal-agreement` | `party`, `in_force`, `original` |
| `company-policy` | `statement`, `owner`, `revision`, `review_cycle`, `original` |
| `impact-assessment` | `processing`, `risks`, `measures`, `officer_advice`, `sign_off` |
| `incident-report` | `what_happened`, `notice`, `recovery` |

### Rules of the list

- A kind says what a record shows, in words that fit any organization. It names no
  record type, module, standard or product.
- A fact is something that a reader can find in one record. "The person is competent"
  is no fact of a training, because the training does not show it.
- A description says what the kind does not show, when a reader could take it to.
- One kind does not stand in for another. A clause that takes either of two kinds
  names both.
- A new kind needs a clause that asks for it. A kind or a fact that a released pack
  needs is not removed or renamed, because the pack would then accept nothing.
- Another module can declare kinds of its own for its own clauses. It uses its own
  names, because the first of two different kinds with one name wins.

The kinds are declared beside the verification catalog
([FR-007](./FR-007-verification-method-catalog.md)), whose `evidence_kind` is another
thing: the sort of run that a verification method gives, such as `Unit`.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-029-AC-1 | The manifest declares exactly the kinds and the facts of the table, each with a description that is not blank. | Test |
| FR-029-AC-2 | No kind has the name of a record type of this module. | Test |

## Dependencies

- **Upstream**: quire-rs FR-105. An engine without it refuses this manifest, because
  it does not know the key `evidence_kinds`.
- **Downstream**: the modules whose types provide a kind, the clause packs, and
  `agent-ix/dossier`
