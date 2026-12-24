---
id: FR-009
title: "Emit one JSON Schema per declared process artifact type from a TypeSpec source"
type: FR
relationships:
  - target: "ix://agent-ix/spec-artifacts-process/US-002"
    type: "implements"
  - target: "ix://agent-ix/filament-core-data/FR-033"
    type: "depends_on"
  - target: "ix://agent-ix/filament-core-data/FR-034"
    type: "depends_on"
---
# FR-009: Emit one JSON Schema per declared process artifact type from a TypeSpec source

## Description

The module build SHALL emit one JSON Schema 2020-12 document per declared process artifact type
from a TypeSpec source that imports `@agent-ix/semantic-core`, using the official
`@typespec/json-schema` emitter at a pinned toolchain, into
`spec_artifacts_process/schemas/`, so that the shipped schema is the compiled one and any drift
between the source and the shipped bytes fails the build.

## Inputs

- `spec_artifacts_process/semantic/main.tsp`: namespace `AgentIx.SpecArtifactsProcess`, decorated
  `@jsonSchema("https://schemas.agent-ix.org/agent-ix/spec-artifacts-process/")`.
- `@agent-ix/semantic-core`, resolved from the scope-routed registry through the user-level
  npm config, supplying `ClauseRef`, `FieldDecl`, `TypeRef`, `Multiplicity`, `ConstraintDecl`,
  `Identifier` and `SemanticId`.
- `@typespec/compiler` and `@typespec/json-schema` as `devDependencies` of
  `spec_artifacts_process/semantic/package.json`, resolved through its committed
  `package-lock.json`.
- `spec_artifacts_process/semantic/scripts/generate.mjs`, Node built-ins only.
- Node 20 or later.

## Outputs

- `spec_artifacts_process/schemas/<Model>.json`, one per model of the module namespace, rendered
  as two-space JSON with one trailing newline.

## Behavior

- If `node` is absent, is older than 20, or `spec_artifacts_process/semantic/node_modules` does not
  hold the pinned compiler, emitter and `@agent-ix/semantic-core`, then the generator SHALL exit
  non-zero naming the missing component and the command that installs it
  (`make semantic-install`), rather than failing inside the compiler.
- `make schemas` SHALL run the generator.
- `make schemas-check` SHALL run the generator with `--check`.
- The generator SHALL compile `spec_artifacts_process/semantic/` with `tsp compile` into a
  temporary directory.
- If `tsp compile` fails, then the generator SHALL write no file under
  `spec_artifacts_process/schemas/`.
- The generator SHALL keep only the emitted files whose `$id` starts with the module base.
- If the emitter writes any entry that is not a top-level `*.json` file, then the generator SHALL
  exit non-zero naming that entry rather than bundling a subset.
- If the emitter leaves any `$id` or `$ref` relative, then the generator SHALL rewrite it to
  `<base><file>` A relative `$ref` matters as much as a
  relative `$id`: it resolves against whatever base the reader happens to have, so one bundle
  means different things to two consumers, and a validator with no base fails to resolve it at
  all.
- Where no `$id` and no `$ref` is relative, the generator SHALL record the normalization as
  `applied: false`.
- Every emitted schema SHALL declare `$schema: https://json-schema.org/draft/2020-12/schema` and
  `$id: https://schemas.agent-ix.org/agent-ix/spec-artifacts-process/<Model>.json`
  matching its file name.
- Every `$ref` in an emitted schema SHALL name either a sibling schema that ships under
  `spec_artifacts_process/schemas/`, or a `https://schemas.agent-ix.org/semantic-core/` model.
- The module SHALL emit one exported model for each of the nineteen declared artifact types —
  `IntendedUse`, `FeatureRiskRating`, `ADR`, `Anomaly`, `DossierDocument`, `Plan`, `Task`, `Review`,
  `SpecReview`, `Finding`, `Feedback`, `TestMatrixIndex`, `TestMatrix`, `Standard`, `SuiteRegistry`,
  `Inspections`, `RoleSpec`, `Rubric`, `SignedArtifactManifest` — and SHALL emit no artifact model
  for a type the manifest does not declare.
- In `--check` mode the generator SHALL write no file anywhere in the repository.
- If any emitted file differs from the committed output, a committed projection under
  `spec_artifacts_process/schemas/` has no emitted counterpart in this run, then the check SHALL exit non-zero naming each such file;
  otherwise it SHALL exit zero.
- The generator SHALL treat a file named `*-frontmatter.schema.json` as hand-authored, neither
  emitting, deleting, nor reporting it, because the frontmatter schemas predate this projection
  and are referenced by `frontmatter_schema_ref`. It SHALL treat the files named in its hand-authored
  list (`scripts/projection.mjs`; today `AnomalyFields.json`) the same way: these are the
  `record_validation` schemas of the YAML-extracted record (FR-014), not projections of a model. A
  file is added to that list by name, never by a suffix.
- `make lint` SHALL run `make schemas-check`, so a `main.tsp` edit that was never regenerated
  fails before push rather than at review.
- The repository SHALL run `make schemas-check` as a local pre-push gate only, never as a
  GitHub-workflow gate, because `@agent-ix/semantic-core` resolves solely through a scope-routed
  registry the workflow does not reach (`agent-ix/filament-core-data#11`). A CI job asserting it
  would fail for a reason that is not a defect in this module, and the pre-push `make lint` is
  where it holds.
- Retired (2026-12-20): the Python package that carried `spec_artifacts_process/schemas/*.json`
  in a wheel and sdist was removed; the npm tarball is the only distribution.
- The repository SHALL mark every file `eol=lf` in `.gitattributes`.
- `scripts/stage-npm.mjs` SHALL stage `schemas/` beside `manifest.yaml` at pack time, so a
  manifest-relative `schema:` path resolves inside the npm tarball.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-009-CON-1 | The build SHALL use the official `@typespec/json-schema` emitter only; no custom emitter and no hand-edited emitted file. | Architecture | Inspection |
| FR-009-CON-2 | The repository SHALL carry no `.npmrc`, no `file:` or `link:` dependency, and no version bound on the TypeSpec toolchain beyond the exact pin. | Packaging | Inspection |
| FR-009-CON-3 | Emission SHALL be deterministic: two runs over one source tree produce byte-identical files. | Integrity | Test |
| FR-009-CON-6 | Every test asserting a property of "every" member of a set SHALL enumerate that set from the manifest or the emitted bundle, never from a list written into the test, so a type added later is covered without editing the test. | Maintainability | Inspection |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-009-AC-2 | Every shipped projection declares the 2020-12 `$schema` and an `$id` of `https://schemas.agent-ix.org/agent-ix/spec-artifacts-process/<Model>.json` matching its file name. | Test |
| FR-009-AC-3 | Every `$ref` across the shipped projections resolves to a shipped sibling or to a semantic-core model; a `$ref` to any other host is absent. | Test |
| FR-009-AC-4 | `make schemas-check` on the committed tree exits zero; after one byte of any shipped projection is changed it exits non-zero naming that file and writes nothing. | Test |
| FR-009-AC-6 | `make schemas-check` on a tree carrying an extra `spec_artifacts_process/schemas/Stale.json` exits non-zero naming that file, while the hand-authored `*-frontmatter.schema.json` files are neither reported nor removed. | Test |
| FR-009-AC-7 | The tree `scripts/stage-npm.mjs` stages carries `manifest.yaml` with a sibling `schemas/` holding `<Model>.json` for every exported model (amended 2026-12-20: the wheel half was retired with the PyPI package). | Inspection |
| FR-009-AC-8 | Running the generator twice over one tree produces byte-identical files. | Test |
| FR-009-AC-10 | With the toolchain uninstalled, the generator exits non-zero naming the missing component and `make semantic-install`, and does not fail inside the compiler. | Test |
| FR-009-AC-13 | Every test in the suite that asserts a property of all declared types derives the type list from `manifest.yaml` or from the emitted bundle; none carries a hard-coded list. | Inspection |
| FR-009-AC-14 | `make schemas-check` neither reports nor removes `AnomalyFields.json`, and still reports a stale `Stale.json`. | Test |

## Dependencies

- **Upstream**: [US-002](../usecase/US-002-declare-process-artifacts-against-semantic-core.md); semantic-core FR-033/FR-034 (`ix://agent-ix/filament-core-data/FR-033`); the generator pattern shipped by `spec-artifacts-iso` FR-005
- **Downstream**: [FR-010](./FR-010-semantic-manifest-contract.md), [FR-011](./FR-011-markdown-record-mapping.md), [FR-012](./FR-012-executable-templates.md), [FR-013](./FR-013-definitions-not-occurrences.md)
