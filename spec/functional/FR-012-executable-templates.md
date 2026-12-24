---
id: FR-012
title: "Executable typed templates and negative counterparts for every declared artifact type"
type: FR
relationships:
  - target: "ix://agent-ix/spec-artifacts-process/US-002"
    type: "implements"
  - target: "ix://agent-ix/spec-artifacts-process/FR-011"
    type: "depends_on"
  - target: "ix://agent-ix/quoin/FR-074"
    type: "depends_on"
---
# FR-012: Executable typed templates and negative counterparts for every declared artifact type

## Description

The module SHALL ship one authoring template per declared artifact type, each of which is a
document its own archetype validates and whose mapped record validates against its emitted
schema, together with a negative counterpart fixture for each rejection the type's contract
states, so that a template is an executable fixture rather than an example nothing checks.

## Inputs

- The emitted schemas of [FR-009](./FR-009-emitted-json-schemas.md) and the mapping of
  [FR-011](./FR-011-markdown-record-mapping.md).
- The four templates the module ships today — `SpecReview.md`, `Feedback.md`, `SuiteRegistry.md`,
  `Inspections.md` — which are the baseline this requirement extends rather than replaces.
- The `body_extraction` locators of each artifact type, which fix the required sections and the
  asserted table shapes a template must satisfy.

## Outputs

- `spec_artifacts_process/templates/<Type>.md` for all nineteen declared artifact types.
- `spec_artifacts_process/templates/Standard.sysml.md`, the alternate `sysml` form of the same
  declarations the `Standard.md` typed `## Properties` table carries.
- One invalid fixture per stated rejection (amended 2026-12-20): a single document under
  `tests/fixtures/documents/invalid/<case>/` with an `expected-diagnostic.txt` naming the
  diagnostics it must raise, or, for the three `Standard` cases Quire refuses at semantic
  extraction, a document under `tests/fixtures/standard/`. The fixtures keep their `expect:` and
  `because:` frontmatter.
- The manifest's `Standard` archetype extended with two `required: false` locators — `properties`
  (the typed declaration section) and `invariants` (its `ocl` clauses).

## Behavior

- Every declared artifact type SHALL have a template at its canonical path,
  `spec_artifacts_process/templates/<Type>.md`.
- Every template SHALL carry frontmatter its type's `frontmatter_schema_ref` accepts, including a
  `type:` equal to the artifact type name.
- Every template SHALL carry every section its type's `body_extraction` marks `required: true`,
  and every asserted table in the template SHALL satisfy that locator's `columns`, `min_rows`,
  `id_pattern`, `column_choices` and `column_patterns`.
- Every template SHALL validate through `quire validate` against this module's own manifest with
  zero error findings.
- The record the FR-011 mapping builds from every template SHALL validate against that type's
  emitted schema.
- `Standard.md` SHALL carry a `## Properties` typed table. `Standard.sysml.md` SHALL carry the
  alternate `sysml` declaration in its own `## Properties` section. A Standard declares the
  properties a conforming artifact carries and the invariants conformance requires.
- No archetype other than `Standard` SHALL require a `Properties` or `Invariants` body locator.
  Those structures describe the Standard itself; making them required on another archetype would
  impose a new document form on its consuming repositories.
- The module SHALL author each golden record from its template and validate it against its emitted
  schema, never producing it by recording whatever a mapping happened to output (since 2026-12-20
  no mapping in this repository reproduces it; see FR-011). A
  blessed output is a snapshot of the mapping's bugs, and the golden record exists precisely to
  catch those; the record is authored, the mapping must reproduce it, and a disagreement is a
  failure rather than a regeneration.
- The `Standard.md` template SHALL carry a `## Properties` section whose table headers are exactly
  `Field | Type | Multiplicity | Constraints` with at least one data row, and an `## Invariants`
  section carrying at least one `### <clauseId>` subsection holding exactly one ```` ```ocl ````
  fence.
- `Standard.sysml.md` SHALL declare exactly the same fields as `Standard.md` in one ```` ```sysml ````
  fence under `## Properties`, and SHALL carry the same `## Invariants` clauses.
- Both `Standard` templates SHALL map to records that differ in no property, because the two forms
  are the same declarations.
- The `properties` and `invariants` locators added to the `Standard` archetype SHALL be
  `required: false`, so every Standard document that validates today keeps validating.
- Every negative fixture SHALL carry frontmatter `expect:` naming the rejection class and
  `because:` naming the rule, and SHALL fail with the diagnostics its `expected-diagnostic.txt`
  names (amended 2026-12-20: the Python suite read `expect:`; the Rust suite reads the file).
- The `expect:` and `because:` keys survive only because every frontmatter schema in this module
  sets `additionalProperties: true`; a later tightening of any of those schemas invalidates the
  whole negative corpus at once, and the module SHALL record that coupling in `mappings.yaml`
  beside the dropped key sets.
- The negative set SHALL cover, at minimum: a missing required section; a required table with zero
  data rows; a row id outside the declared `id_pattern`; a cell outside a declared
  `column_choices`; a `Status` cell outside the four-marker pattern; a `Traces To` cell the pattern
  rejects; a dropped required column; a duplicate row id (not exercised since 2026-12-20: the pinned Quire
  reports no duplicate `Test ID` within one matrix); a `Standard` carrying both the typed
  table and the `sysml` fence; a `Standard` clause subsection with no fence; and a `Standard`
  clause id that is not an `Identifier`.
- No negative fixture SHALL live under `spec/`.
- The trace-target `exclude` globs SHALL keep covering `tests/**`, so no fixture mints an id in
  this repository or a consuming one.
- If a template stops validating or its record stops matching its schema, then the suite SHALL
  fail rather than skip, because a template every author copies is the module's most-used
  document.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-012-CON-1 | A template SHALL contain no placeholder that its own archetype rejects; the shipped bytes are the fixture. | Integrity | Test |
| FR-012-CON-2 | Adding a template SHALL NOT add a required section, a required column, or a vocabulary member to any archetype. | Compatibility | Test |
| FR-012-CON-3 | Each canonical negative fixture for an FR-012 rejection case SHALL reside under `tests/fixtures/` and outside shipped package contents (amended 2026-12-20: was `tests/fixtures/negative/`). | Packaging | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-012-AC-1 | A `<Type>.md` template exists at the canonical path for each of the nineteen declared artifact types, and `Standard.sysml.md` exists as the alternate Standard form. | Test |
| FR-012-AC-2 | Every canonical template, held byte for byte in the valid fixture corpus, validates through `quire validate --okf --strict` with no finding, and `Standard.sysml.md` validates in place of `Standard.md` (amended 2026-12-20). | Test |
| FR-012-AC-3 | Retired (2026-12-20): the FR-011 reference mapping was removed with the module's Python tooling. | Inspection |
| FR-012-AC-4 | Every section each type's `body_extraction` marks required is present in that type's template, and every asserted table in a template satisfies its locator's asserts. | Test |
| FR-012-AC-5 | `Standard.md` carries the typed `## Properties` table and at least one `ocl` clause; `Standard.sysml.md` declares the same fields in one `sysml` fence, and the two map to records that differ in no property. | Test |
| FR-012-AC-6 | The `Standard` archetype's added `properties` and `invariants` locators are both `required: false`, and a Standard document carrying neither section still validates. | Test |
| FR-012-AC-7 | Every invalid fixture fails with every diagnostic its `expected-diagnostic.txt` names, and no invalid fixture passes (amended 2026-12-20: was each fixture's `expect:` frontmatter). | Test |
| FR-012-AC-8 | Each of the eleven stated rejection cases has its named negative fixture, which declares and produces that case's rejection reason; the duplicate-row-id case is not exercised since 2026-12-20 (see Behavior). | Test |
| FR-012-AC-9 | No file under `tests/fixtures/` is in the npm tarball (`make pack` lists exactly the manifest, schemas, templates, README and LICENSE), and `quire coverage` over this repository mints no id from it (amended 2026-12-20: the wheel and sdist were retired). | Integration |
| FR-012-AC-10 | `Standard.md` carries the typed table under `## Properties`, and `Standard.sysml.md` carries the alternate declaration as a `sysml` fence; other archetypes do not require `Properties` or `Invariants` locators. | Test |
| FR-012-AC-11 | Retired (2026-12-20): the reference mapping that reproduced the golden records was removed; the records are kept as authored. | Inspection |

## Dependencies

- **Upstream**: [FR-011](./FR-011-markdown-record-mapping.md); quoin FR-074 (`ix://agent-ix/quoin/FR-074`)
