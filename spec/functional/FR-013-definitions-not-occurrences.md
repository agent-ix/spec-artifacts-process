---
id: FR-013
title: "Authored process definitions are separated from execution occurrences"
type: FR
relationships:
  - target: "ix://agent-ix/spec-artifacts-process/US-002"
    type: "implements"
  - target: "ix://agent-ix/spec-artifacts-process/FR-009"
    type: "depends_on"
  - target: "ix://agent-ix/engineering-assurance/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/engineering-assurance/FR-008"
    type: "depends_on"
---
# FR-013: Authored process definitions are separated from execution occurrences

## Description

Every model this module emits SHALL describe an authored process definition or an authored
evidence act, and SHALL NOT carry a property that records the outcome of a verification run, so
that a Plan or Task definition can never be reused as an execution record and a reader can tell
from the schema alone which concept a document owns.

## Inputs

- The emitted models of [FR-009](./FR-009-emitted-json-schemas.md).
- The evidence-layer split this module already declares in FR-006: the authored half is
  `SuiteRegistry` and `Inspections`; the machine-transcribed half — `bindings.json`,
  `baseline.json`, `runs/**` — is typeless and corpus-invisible, and its schemas are owned by
  Engineering Assurance and quoin.
- The `verification_catalog` of FR-007, which names methods rather than runs.

## Outputs

- A `definition` / `evidence-act` role recorded per exported model in `mappings.yaml`, and a
  documented list of the run-record concepts this module deliberately does not model.

## Behavior

- `Plan`, `Task`, `ADR`, `Review`, `SpecReview`, `Finding`, `Feedback`, `TestMatrixIndex`,
  `TestMatrix` and `Standard` SHALL carry the role `definition`.
- `SuiteRegistry` and `Inspections` SHALL carry the role `evidence-act`: each records that a human
  or a named command was declared as the source of evidence, not what a particular run produced.
- `SignedArtifactManifest` SHALL carry the role `evidence-act`: it records a person's signed
  acceptance of an exported artifact and its source/profile identity, not a verification run.
- No emitted model SHALL declare a property naming a run identifier, a run timestamp, a duration, a
  pass/fail count, a log location, or an artefact produced by a run.
- The `spec-artifacts-process` module SHALL treat an authored `TestMatrix` `Status` marker as an
  optional tracking annotation and SHALL NOT treat it as execution evidence or require it for
  criterion coverage; `quire matrix` computes criterion coverage from requirements and test tags.
- The `Inspections` model SHALL carry a row's `Commit` and `Verdict` as the authored record of an
  inspection act — who performed it, against which commit, with what verdict — because that record
  *is* the evidence for a method that produces no source symbol rather than a transcription of a
  machine run.
- A `SuiteRegistry` row SHALL declare a suite's identity, command, tool and evidence kind.
- A `SuiteRegistry` row SHALL declare nothing about any particular execution of that suite.
- A `SignedArtifactManifest` SHALL carry the standard `id`, `title` and `type` identity fields.
  Its `content` names the exact exported bytes; each profile item is `supplied` or `accepted`, and
  an accepted item includes its exact confirmation path and full revision. A reader SHALL resolve
  each section/item pair as one unique item from the same profile at the recorded source commit;
  supplied coordinates SHALL match that resolved profile item, and accepted confirmation
  coordinates SHALL match the exact confirmation attached to it. The detached signature uses the
  SSHSIG wire format and fixed `signed-artifact-manifest` purpose and SHALL verify over the exact
  manifest file bytes without reserialization.
- Where a definition needs to refer to an occurrence, the reference SHALL be a `SemanticId` or an
  authored id token, never an embedded run record.
- The module SHALL record, in `mappings.yaml`, that run records, binding records, baselines and
  freshness are owned by Engineering Assurance and quoin, so an absent property reads as "owned
  elsewhere" rather than "not yet written".
- `Finding` SHALL remain a document type distinct from the `FND-` rows inside a `SpecReview`,
  because the document is a child of `Review` while the rows are a `SpecReview` property.
- The module SHALL keep the two id namespaces distinct, `FIND-` for the document and `FND-` for
  the row.
- The `SpecReview` model SHALL carry its findings rows with their `refs` and optional
  `escapeCause`, so a finding stays queryable from the review that raised it and grounded in the
  artifacts it names.
- The `TestMatrix` and `TestMatrixIndex` models SHALL carry the trace tokens of each row as an
  ordered list, so the coverage relationship a matrix asserts stays queryable without re-parsing
  the cell.
- This requirement SHALL change no archetype declaration: it constrains what the emitted models
  may contain, and every existing document keeps validating unchanged.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-013-CON-1 | Each emitted model SHALL carry exactly one role, so no model is reused for both a definition and an occurrence. | Architecture | Test |
| FR-013-CON-2 | The module SHALL NOT declare a schema for a run record, a binding record or a baseline, because those are owned by Engineering Assurance and quoin. | Scope | Inspection |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-013-AC-1 | Every exported model carries exactly one role, `definition` or `evidence-act`, and the assignment matches the list above, including `SignedArtifactManifest` as an `evidence-act`. | Test |
| FR-013-AC-2 | No emitted model declares a property whose **name** matches the run-record lexicon (`run`, `runId`, `startedAt`, `finishedAt`, `duration`, `passed`, `failed`, `log`, `artifact`) as a whole word. | Test |
| FR-013-AC-3 | `Plan` and `Task` declare no execution property; a Task record carries its authored `track`, dependencies and verification references only. | Test |
| FR-013-AC-4 | `SpecReview` findings rows carry `id`, `severity`, `summary`, `refs` and an optional `escapeCause`, and a `Finding` document id matches `FIND-` while a row id matches `FND-`. | Test |
| FR-013-AC-5 | `TestMatrix` and `TestMatrixIndex` rows carry their trace tokens as an ordered list, and a matrix record answers "which criteria does this row claim to cover" without re-parsing the cell. | Test |
| FR-013-AC-6 | `mappings.yaml` records the run-record concepts this module does not model and names their owner. | Test |
| FR-013-AC-8 | A reviewer has read every emitted model's property documentation and recorded that none *means* a run outcome under a different name. A test can check names; only a reader can check meaning, and presenting that judgement as a test would be the fabrication this module's own escape-cause vocabulary exists to name. | Inspection |
| FR-013-AC-9 | A TestMatrix row may omit `Status`; when present it is an authored tracking annotation, and criterion coverage is computed from requirements and test tags without requiring that value | Test |
| FR-013-AC-10 | The strict corpus accepts a `SignedArtifactManifest` with a supplied item and an accepted item carrying its full confirmation, and refuses accepted items with a missing or invalid confirmation and supplied items carrying a confirmation; its signature purpose is the closed `signed-artifact-manifest` value and its format is the closed `detached-v1` value. | Test |

## Dependencies

- **Upstream**: [FR-006](./FR-006-evidence-layer-archetypes.md), [FR-007](./FR-007-verification-method-catalog.md), [FR-009](./FR-009-emitted-json-schemas.md); engineering-assurance FR-004 and FR-008 (`ix://agent-ix/engineering-assurance/FR-004`, `ix://agent-ix/engineering-assurance/FR-008`), which own evidence state and the verification-semantics split this requirement defers to
- **Downstream**: the Engineering Assurance reconciliation of run records, outside this module
