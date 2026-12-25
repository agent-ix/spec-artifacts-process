---
id: FR-004
title: "Traceability declaration: what mints trace ids, what references them, how a test carries one"
type: FR
relationships:
  - target: "ix://agent-ix/quire-rs/spec/functional/FR-050"
    type: "requires"
    cardinality: "1:1"
  - target: "ix://agent-ix/quire-rs/spec/functional/FR-051"
    type: "requires"
    cardinality: "1:1"
  - target: "ix://agent-ix/quire-rs/spec/functional/FR-094"
    type: "requires"
    cardinality: "1:1"
---
# FR-004: Traceability declaration: what mints trace ids, what references them, how a test carries one

## Description

The module **SHALL** declare a complete `traceability:` model — trace targets,
document references, and the trace-tag grammar — so `quire coverage` can
reconcile a Test Matrix claim against a real test.

Coverage is not an engine concept: quire knows nothing of "FR", "AC" or "TC",
and `trace_tags` and `document_references` are the two registries with **no
engine fallback** (unlike `observable_verbs` and `vacuous_predicates`, which
modules only extend). Undeclared means an empty registry, which means no
`verifies` relation can ever be minted, which means every row in the ecosystem
is unbacked. [FR-051](ix://agent-ix/quire-rs/spec/functional/FR-051) specified
the three marker forms and deferred the production declaration to "a follow-up
change in `spec-artifacts-iso`"; this requirement is that follow-up, landing
here because the rest of the model is already here and a model split across two
modules can version apart.

## Inputs

- The module manifest's `traceability:` block
- A repository scope: a spec bundle plus the source tree its trace tags live in

## Outputs

- A `TraceabilityModel` that loads and validates (quire-rs `traceability.rs`)
- A non-empty `quire coverage` rollup over any repo in the ecosystem

## Behavior

- `trace_targets` **SHALL** mint test-case ids from the Test Matrix and
  acceptance-criterion ids from `FR`, `NFR` and `interface` documents. An
  acceptance-criterion target bound to an archetype whose template does not
  guarantee the minting section on every document **SHALL** declare
  `required: false`, so an ordinary document of that archetype without the
  section is healthy rather than a false `section-matches-nothing`.
- `trace_targets` **SHALL** mint a `typed-test-case` target from the
  frontmatter `id` of each `TC` document (`from: frontmatter_id`) and an
  `evaluation-scenario` target from the `Eval` column of an `index` document's
  `Scenarios` table. Both **SHALL** declare `required: false` and `evidence:
  reference-only`: they let a reference to such a test case resolve, and add no
  row to the evidence denominator.
- The `verification`, `nfr-verification`, `interface-verification` and
  `anomaly-fix-verification` document references **SHALL** resolve against
  `test-case`, `typed-test-case` and `evaluation-scenario`. A reference to an
  id none of them mints **SHALL** still be reported as a dangling reference.
- `trace_targets` **SHALL** mint a `constraint` target from the `FR` `##
  Constraints` section's `ID` column, the same archetype-bound, `exclude`-scoped
  shape as `acceptance-criterion` — a `-CON-` id is minted by the same
  mechanism a criterion id already is, because the section is a table with an
  `ID` column exactly like `## Acceptance Criteria` (PLAT-1079). The `constraint`
  target **SHALL** declare no `evidence: reference-only`: a constraint is a
  criterion, and it enters the same evidence-bearing denominator
  `acceptance-criterion` does. An `Inspection`-verified `-CON-` row is handled
  by its declared method, not by excluding the row — the computed matrix
  reports it under `method-without-symbol` the same way an `Inspection`-verified
  acceptance criterion already is, never as an unbacked test-case claim.
  `constraint` **SHALL** be added to the `targets` of both `traces-to`
  (`manifest.yaml:948`) and `inspection-obligation` (`manifest.yaml:896-899`):
  declaring the target alone mints the id but resolves no existing `-CON-`
  reference in a `Traces To` cell and discharges no constraint through an
  `Inspections` record, so both reference declarations widen alongside it.
- A `Verification` cell in an `FR`, `NFR` or `interface` Acceptance Criteria
  table **SHALL** name a method or the explicitly declared retirement token
  `Withdrawn`, with no `TC-…`/`IT-…` id. TC ids are
  retired ecosystem-wide (epic PLAT-1076): a criterion is now bound to its
  evidence directly by trace tag, so a lingering test-case id in that cell is
  stale data. This is enforced as a declarative `lint_rules` entry (quire-rs
  FR-036, `table_column_values`), not a `document_references`/`trace_targets`
  change — quire-rs rejects a `document_references` entry that declares an
  empty `targets` at module load (confirmed against
  the pinned engine, so an earlier draft of this requirement that emptied
  `verification`/`nfr-verification`'s `targets` would have failed module load
  for every consumer). The lint rule does not change the `verification`,
  `nfr-verification` and `interface-verification` document references: they
  keep resolving a `TC-…` id against the test-case targets above, and are
  retired later, with the Test Matrix itself.
  - The rule's `allowed` set **SHALL** be the four IADT classes
    (`Test`/`Inspection`/`Analysis`/`Demonstration`) **union** every method id
    the manifest's `verification_catalog` declares, **union** the module's
    `traceability.vocabularies.retired` tokens — `unit-testing`,
    `property-based-testing`, `fuzzing`, `agent-behaviour-eval`, and every
    other catalog key — derived from the manifest, not hand-maintained
    as a second list. A `Verification` cell is also the `acceptance-criterion`
    obligation's `method_column`, and quire-rs FR-054-AC-11 accepts either a
    class or a catalog method id there; restricting the lint rule to the four
    classes alone would warn on an author who follows FR-007's own CR-005
    guidance and writes the precise method (`property-based-testing`) instead
    of the class (`Test`). `Eval` and `Manual` **SHALL NOT** be added: they
    are `traceability.vocabularies.test_type` (Test Matrix) values, not
    catalog method ids, and this column is never populated from that
    vocabulary.
  - The lint rule **SHALL** declare `severity: warning`. This SHALL is
    already violated by existing `Test (TC-…)`/`Inspection
    (TC-…)` cells across this repository's own FR/NFR Acceptance Criteria
    tables — an error-severity rule would fail
    every one of them the moment it shipped. **PLAT-1081** sweeps and clears
    that existing population; **PLAT-1082** promotes the rule from `warning`
    to `error` once the sweep clears it. Neither is this ticket's job.
  - This requirement's own new rows — FR-004-AC-20, FR-004-AC-21 and
    [FR-007-AC-15](./FR-007-verification-method-catalog.md) — **SHALL** name a
    bare method in their own `Verification` cell (no `TC-148`/`TC-149`/`TC-150`
    in the cell), so the criteria that mint this rule do not themselves
    violate it. Each binds to its TC row by the TC row's own
    `Traces To` cell, which is a different column and is not affected.
  - **This module owns the `FR`/`NFR`/`interface` `Verification`-column
    contract**, because it already owns the `verification_catalog` (FR-007)
    and the obligation sources that read the cell (FR-007-AC-8/AC-15) — the
    lint rule is a third thing reading a cell this module already governs
    two ways, not a new cross-module reach. `spec-artifacts-iso` declares a
    duplicate, conflicting rule today (`ac-verification-method`,
    `manifest.yaml:795-803`) that admits a `TC-\d+` annotation the rule above
    rejects; since `lint_rules` merge across every loaded module, the two
    contradict for the same column. **PLAT-1085** removes `iso`'s rule and
    drops the `TC-…` annotation from its StR sibling rule. PLAT-1085 and this
    module's release **SHALL** ship together — a released default module set
    **SHALL NOT** carry both contracts at once.
- The module **SHALL** declare `traceability.vocabularies.retired: [Withdrawn]`
  for explicitly withdrawn verification rows. `Withdrawn` is a historical
  disposition, **not** a verification method or a `no_source_symbol` exemption;
  it **SHALL NOT** appear in `verification_catalog`, `test_type` or
  `no_source_symbol`. The existing `status.retired: ["⛔"]` declaration **SHALL**
  remain distinct and unchanged. Coverage interprets the exact declared token
  through quire-rs FR-050's retirement contract, preserving criterion ids,
  statements and reasons while excluding retired rows from live unbacked
  behavior. The module **SHALL NOT** infer retirement from Criteria prose or
  treat `Planned`, `Test`, `Inspection` or `Analysis` as retirement tokens.
- **Every** target and reference **SHALL** be bound by `archetype`, the Test
  Matrix included, and **SHALL NOT** declare a `document` path — quire-rs
  deleted that form (CR-062) and rejects the key outright.
- There **SHALL** be one entry per *kind* of table, never one per filename. The
  retired form needed three near-identical entries — `spec/tests.md`,
  `spec/matrix.md`, `spec/evals.md` — and still reached nothing nested, so a
  matrix at `spec/<module>/matrix/tests.md` minted zero ids however correctly it
  was authored. A matrix is reached by what it *is*, not by what it is called.
- Every target and reference **SHALL** declare an `exclude` covering every
  test-tree convention in the ecosystem — `tests/**`, `tests_integration/**` and
  `fixtures/**`.
  Archetype binding admits fixtures, because a fixture exercising the
  `FR` contract *is* typed `FR` — that is what makes it a fixture. Scope
  exclusion, not the absence of typed fixtures, is what keeps a phantom id out
  of the rollup.
- `trace_tags.markers` **SHALL** declare one canonical marker per supported
  language — Python `@pytest.mark.trace(...)`, Rust `#[trace(...)]`, TypeScript
  `trace(...)`, shell `# trace: ...`, C and C++ `IX_TRACE(...);`, C# `[Trace(...)]`,
  Java `@Trace(...)`, Go `ixtrace.Verifies(t, ...)` — each carrying an authoring `template`,
  which is what makes a migration suggestion derivable. The shell form declares
  `syntax: comment` and an `entry_paths` glob list containing
  `scripts/audits/**/*.sh` and `selftest/**/run.sh`; only a script matching a
  declared glob can bind. This includes selftest run scripts while keeping
  unrelated production shell scripts out of scope (quire-rs FR-051-AC-38).
- The `typescript` forms under `trace_tags.markers` and `trace_tags.implements`
  **SHALL** be the JavaScript forms too: Quire reads `.js`, `.mjs`, `.cjs`,
  `.jsx`, `.mts` and `.cts` source as TypeScript (quire-rs FR-051-AC-94), so the
  module **SHALL NOT** declare a separate form for JavaScript.
- The C and C++ forms **SHALL** be `c-trace-macro` and `cpp-trace-macro` under
  `trace_tags.markers`, with `syntax: c_macro`, one shared pattern and the
  template `IX_TRACE({ids});`, where `{ids}` renders the ids as quoted literals
  joined by `, ` (quire-rs FR-051-AC-91 to AC-93). The pattern **SHALL** match the
  whole mark, from the macro name through the semicolon, and **SHALL** capture one
  or more double-quoted ids separated by commas. A literal that is not one id
  **SHALL** bind nothing. The engine reads 1 to 16 plain string literals, so
  an identifier, a prefixed, escaped or adjacent literal, a trailing comma and a
  17th id bind nothing. Text that is not a mark is ordinary C or C++, and where
  that is invalid the engine does not read the file and reports it. A range in a mark **SHALL** reach the engine so that it is
  reported (quire-rs FR-051-AC-28). An engine without `syntax: c_macro` refuses a
  model that declares it, so a module release that carries these forms **SHALL**
  follow the engine releases that read them.
- `trace_tags.implements` **SHALL** retain the templated Rust
  `Implements:` line-comment form and add a templated Rust `#[implements(...)]`
  attribute form.
- `trace_tags.implements` **SHALL** declare structural forms for Python and
  TypeScript (quire-rs FR-062 syntax positions), in this order and with these
  templates, where `{ids}` renders the ids as quoted literals joined by `, `:
  Python `python-implements-decorator` (`syntax: python_decorator`, template
  `@implements({ids})`); TypeScript `typescript-implements-decorator`
  (`syntax: typescript_decorator`, template `@implementing({ids})`) first, then
  `typescript-implements-wrapper` (`syntax: typescript_wrapper`, template
  `implementing({ids})`). Which of a language's forms the quire-rs advisory names
  for a given symbol is decided by that symbol's language and syntax position, as
  quire-rs FR-062-AC-26 states.
- Each structural pattern **SHALL** match its complete candidate — the whole
  decorator node including `@`, or the whole inner call of the wrapper — and
  **SHALL** capture one or more separately **double-quoted** ids, as `ix-trace-py`
  and `ix-trace-ts` accept them; a single-quoted, raw, triple-quoted, template
  or concatenated literal binds nothing. A pattern that matches only part of a candidate binds
  nothing (quire-rs FR-062).
- **Spellings.** The engine resolves no imports. The shipped patterns **SHALL**
  accept exactly these spellings: Python `implements(...)` and
  `ix_trace_py.implements(...)`; TypeScript `implementing(...)` and
  `ixTrace.implementing(...)`, where `ixTrace` is the namespace-import name
  `ix-trace-ts` documents (`import * as ixTrace from "@agent-ix/ix-trace-ts"`).
  A renamed import (`import ix_trace_py as t`, `import { implementing as impl }`),
  or any other qualifier, is not resolved and binds nothing. Every structural
  pattern **SHALL** be anchored at the start of its candidate (`\A`), so a
  spelling it does not name, such as `t.implementing("X")`, contains no
  substring a search can match and raises no `partial-implements-syntax-match`
  finding.
- **Replacement of the comment forms.** In one change, the module **SHALL**
  declare the structural Python and TypeScript `implements` forms and **SHALL**
  remove the `python-implements-line` and `typescript-implements-line` forms, and
  that change **SHALL** ship with the engine release that accepts the new `syntax`
  values. There is no coexistence window and no precondition measurement. After
  it, `# Implements:` and `// Implements:` bind nothing, and the quire-rs advisory
  (FR-051-AC-22) names the structural replacement for a comment id that remains.
  The manifest declares the structural forms and no comment form for either language.
- The Rust line-comment `implements` form **SHALL** require the literal
  keyword `Implements:` before a comma-separated id list. The keyword is the prose guard:
  a sentence that merely names a requirement matches nothing.
- The Rust `implements` attribute form **SHALL** capture one or more separately quoted
  ids, separated by commas, as accepted by `ix-trace-rs`.
- The C and C++ `implements` forms **SHALL** be `c-implements-macro` and
  `cpp-implements-macro` under `trace_tags.implements`, with `syntax: c_macro`,
  one shared pattern and the template `IX_IMPLEMENTS({ids});`. The pattern
  **SHALL** be the pattern of the test forms with the macro name `IX_IMPLEMENTS`
  in place of `IX_TRACE`, so one rule for id lists and ranges serves both marks.
- A C or C++ mark **SHALL** bind to the function, method or named class, struct,
  union, enum or namespace whose definition is the next code after it, inside or
  outside a class body. Stacked marks all bind to it, and blank lines and comments
  between a mark and the definition change nothing. A declaration without a body,
  such as a prototype in a header, is no definition, so a mark above it binds
  nothing. A struct, union or enum without a name that a `typedef` defines is
  named by the typedef, so a mark above `typedef struct { int on; } pump_t;`
  binds to `pump_t` (quire-rs FR-051-AC-60). With its own name,
  `typedef struct pump { int on; } pump_t;`, the mark binds to `pump`. A
  `typedef` that declares only pointers or arrays of an unnamed type, and a C++
  unnamed namespace, have no name, so a mark above them binds nothing.
- **Replacement of the C and C++ comment forms.** In one change, the module
  **SHALL** declare the macro forms above and **SHALL** remove the
  `c-trace-comment`, `cpp-trace-comment`, `c-implements-comment` and
  `cpp-implements-comment` forms, and that change **SHALL** ship with the engine
  release that accepts `syntax: c_macro`. There is no coexistence window. After
  it, `// trace:` and `// implements:` bind nothing in C and C++. The manifest
  declares the macro forms and no comment form for either language.
- The Ada and SPARK forms **SHALL** be `ada-trace-comment` under
  `trace_tags.markers` and `ada-implements-comment` under `trace_tags.implements`,
  each with `language: ada` and `syntax: comment`, templates `-- trace: {ids}` and
  `-- implements: {ids}`, and no `entry_paths`. The mark is one whole `--` comment.
  The pattern **SHALL** match the keyword and a list of ids in the shape the C and
  C++ mark patterns capture, comma separated, all bare or all quoted, with no other
  text, so one rule for ids and ranges serves every form. Quire-rs FR-051 decides which declarations are tests and
  where a comment stands above a declaration.
- The C# forms **SHALL** be `csharp-trace-attribute` under `trace_tags.markers`
  and `csharp-implements-attribute` under `trace_tags.implements`, each with
  `language: csharp` and `syntax: csharp_attribute`, the templates `[Trace({ids})]`
  and `[Implements({ids})]`, and no `entry_paths`. The pattern **SHALL** match one
  whole attribute, without its brackets: `Trace` or `Implements`, optionally with
  the `Attribute` suffix and the `IxTrace.` or `global::IxTrace.` qualifier,
  whitespace allowed before the parenthesis, and one or more plain string
  literals of one id each. The module **SHALL NOT** declare a comment form for
  C#. Quire-rs FR-051 decides which methods are tests and which declaration an
  attribute binds.
- The Java forms **SHALL** be `java-trace-annotation` under `trace_tags.markers`
  and `java-implements-annotation` under `trace_tags.implements`, each with
  `language: java` and `syntax: java_annotation`, the templates
  `@Trace({ {ids} })` and `@Implements({ {ids} })`, and no `entry_paths`. The
  pattern **SHALL** match one whole annotation, from its `@`: `Trace` or
  `Implements`, bare or with the `io.github.agentix.trace.` qualifier,
  whitespace allowed before the parenthesis, and one plain string literal of one
  id, or a brace list of them that may end in a comma. The module **SHALL NOT**
  declare a comment form for Java. Quire-rs FR-051 decides which methods are
  tests and which declaration an annotation binds.
- The Go forms **SHALL** be `go-trace-call` under `trace_tags.markers`, with
  `language: go`, `syntax: go_call` and the template
  `ixtrace.Verifies(t, {ids})`, and `go-implements-directive` under
  `trace_tags.implements`, with `language: go`, `syntax: comment` and the
  template `//ix:implements {ids}`, neither with `entry_paths`. The call pattern
  **SHALL** match the whole line the engine writes for a call: `ixtrace.Verifies`,
  one identifier, then one or more double-quoted ids. The directive pattern
  **SHALL** match the whole comment: `//ix:implements`, spaces or tabs, then ids
  separated by commas. An id **SHALL** have the shape the C# forms capture, with
  no range. Quire-rs FR-051 decides which functions are tests, which calls are
  readable and where a comment stands above a declaration. The oldest engines
  that read these forms are quire-cli 0.59.1 (quire-rs `93d069f7`) and Quoin
  0.54.0. An older engine refuses a model that declares them, so a module release
  that carries them **SHALL** follow those releases.
- The module **SHALL** declare the `implements` forms as a list separate from `markers`,
  never as a flag on one. `markers` mint `verifies` — evidence, which may back an
  acceptance criterion — and `implements` mints scope, which may not. A shared
  list with a discriminator field would put one typo between the two.
- `trace_tags.formalizes` **SHALL** declare one source comment form,
  `qsl-formalizes-comment`, as a third list beside `markers` and `implements`.
  The QSL form uses `language: qsl`, `syntax: comment`, pattern
  `^//\s*formalizes:\s*(.*)$`, and template `// formalizes: {ids}`.
  Authors place the marker above the QSL declaration and join unquoted IDs
  with `, `. The pattern accepts empty and comma-only lists so Quire can
  report invalid claims at the marker location. Quire-rs FR-094 owns marker
  attachment, resolution, and diagnostics.
  The module **SHALL** reserve QSL forms for `formalizes`. Lean bindings
  come from the compiler-exported manifest. A `formalizes` relation
  contributes zero obligation coverage.
- Every `document_references` entry **SHALL** name only declared `targets`, and
  **SHALL** opt into `expand_ranges` and `strip_annotations` where the corpus
  authors ranges (`FR-001-AC-1 .. FR-001-AC-4`) or qualifiers
  (`TC-024 (blocked: …)`) — both default off (FR-050-AC-12).

## Acceptance Criteria

> **CR-PLAT-1236 (2026-11-02):** IR-1141 retains withdrawn criterion ids
> and reasons as historical tombstones with `Verification: Withdrawn`.
> The global retired Status marker cannot describe those cells, and treating
> them as unknown verification methods invents live evidence obligations.
> Declare the exact retirement token separately from methods and non-symbol
> verification. Extend this module's owning Verification lint vocabulary by
> that same declared set so it does not contradict its coverage declaration.
> Quire-rs FR-050 owns the engine interpretation; this module change alone
> does not supply engine support or claim a strict-coverage execution pass.

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-004-AC-1 | The model declares trace targets minting test-case ids from the Test Matrix and acceptance-criterion ids from `FR`, `NFR` and `interface`, and loads without a validation error | Test |
| FR-004-AC-2 | Every trace target and document reference is bound by `archetype` and declares no `document` path, the Test Matrix included; matrix entries additionally declare an `exclude` covering test data; and there is exactly one entry per kind of table (`test-case`, `traces-to`), never one per matrix filename | Test |
| FR-004-AC-3 | `trace_tags.markers` declares exactly one marker for each of rust, python, typescript, shell, c, cpp, ada, csharp, java and go, each declares a `template`, and the shell marker declares `syntax: comment` with `entry_paths` covering audit scripts and selftest `run.sh` scripts while excluding unrelated production scripts | Test |
| FR-004-AC-5 | Every `document_references.targets` name is a declared trace target, and every `pattern` compiles with at least one capture group | Test |
| FR-004-AC-6 | `quire coverage` over this repo reports a non-zero backed count and mints no rows from `tests/fixtures/` | Test |
| FR-004-AC-7 | The model declares `vocabularies.test_type_column` and a `no_source_symbol` list naming only test-type values whose verification method mints no source symbol. | Test |
| FR-004-AC-9 | Every `trace_targets` entry and every `document_references` entry declares a non-empty `exclude` covering every test-tree convention (`tests/**`, `tests_integration/**`, `fixtures/**`), so a typed fixture mints no id in any consuming repository. Since CR-062 this covers the matrix entries too, and is what makes archetype binding safe for them. | Test |
| FR-004-AC-10 | `trace_tags.implements` declares exactly the existing templated Rust `Implements:` line-comment form plus the new templated Rust `#[implements(...)]` attribute form. Python and TypeScript declare no `implements` line-comment form (AC-37). | Test |
| FR-004-AC-12 | `vocabularies.test_type` declares the three ISO 29148 verification methods — `Inspection`, `Analysis`, `Demonstration` — alongside the harness kinds, and `no_source_symbol` carries the two that mint no symbol (`Inspection`, `Analysis`) but not `Demonstration`, which is observed running. | Test |
| FR-004-AC-13 | The `Traces To` column pattern admits a lone `-` as the explicit no-trace form for a row that traces to nothing, and still rejects prose, a bare word, and a malformed id. | Test |
| FR-004-AC-14 | `trace_targets` declares a target minting StR validation-criterion ids from the `Validation Criteria` table, and declares none for IT or US — whose criteria are list items and headings, which a `section`+`id_column` target cannot mint. | Test |
| FR-004-AC-19 | The `interface-acceptance-criterion` target declares `required: false`, so a corpus with no `interface` documents or an `interface` document without an Acceptance Criteria section is healthy; and an `interface_NNN-AC-N` id resolves everywhere an `FR`/`NFR` acceptance-criterion id already does — `inspection-obligation`, `traces-to`, the `Traces To` column check, the declared `implements` forms, and a new `interface-verification` reference covering its own `Verification` column. | Test |
| FR-004-AC-20 | A `constraint` trace target is declared: archetype `FR`, section `Constraints`, `id_column: ID`, the same `exclude` glob set and evidence posture (`source`, not `reference-only`) as `acceptance-criterion`. `constraint` is added to the `targets` of `traces-to` and `inspection-obligation`. `quire coverage --json` over this repository mints `FR-NNN-CON-N` rows among `minted_targets`, and no authored `-CON-` reference in this repository reports `dangling-trace-reference`. | Test |
| FR-004-AC-21 | A `lint_rules` entry (`table_column_values`, `severity: warning`) scoped to `FR`/`NFR`/`interface` requires the `Acceptance Criteria` table's `Verification` column to hold one of the four IADT classes (`Test`/`Inspection`/`Analysis`/`Demonstration`), a `verification_catalog` method id or an explicitly declared `vocabularies.retired` token, with no trailing `TC-…`/`IT-…` id. `quire lint --module <this module>` over a fixture document whose `Verification` cell reads `Test (TC-999)` reports a warning-severity finding naming the id; a cell naming a bare class or a bare catalog method id (e.g. `property-based-testing`) raises nothing; the rule is advisory, evaluated only by `quire lint`, and `quire validate` does not evaluate `lint_rules` at all. The lint rule does not change the `verification`/`nfr-verification`/`interface-verification` document references. | Test |
| FR-004-AC-22 | The lint rule's `allowed` set is exactly the four IADT classes union every key of the manifest's `verification_catalog` union the manifest's `traceability.vocabularies.retired` tokens — derived, not hand-maintained: a test loads both and asserts set equality, so an entry added to the catalog and the lint rule's `allowed` list cannot drift apart. `Eval` and `Manual` (`traceability.vocabularies.test_type` values, not catalog keys) are absent from `allowed`. | Test |
| FR-004-AC-23 | The model declares exactly `vocabularies.retired: [Withdrawn]`, disjoint from the verification catalog, test types and `no_source_symbol`. The existing retired Status marker remains `⛔`. The Verification lint rule accepts the declared retirement token and still rejects `Planned` and misspelled retirement values; it does not classify them as retirement. | Test |
| FR-004-AC-25 | The Rust `implements` attribute form captures each separately quoted id in a one- or multi-literal `#[implements("ID1", "ID2")]` attribute, including a trailing comma and an `interface_004-AC-1` id. | Test |
| FR-004-AC-26 | Withdrawn by PLAT-866: the Python and TypeScript `Implements:` line-comment forms it constrained are removed; AC-34 and AC-37 state the replacement. | Withdrawn |
| FR-004-AC-27 | Rust `implements` binds no scope from a syntactically complete attribute example inside a block comment or multi-line raw string. | Test |
| FR-004-AC-28 | The Rust `implements` attribute mints production implementation scope and does not mint verification evidence. | Test |
| FR-004-AC-29 | Rust `implements` binds a valid attribute followed by a trailing `//` comment or by its item on the same line. | Test |
| FR-004-AC-30 | Malformed Rust attributes and prose naming a requirement bind no implementation scope. | Test |
| FR-004-AC-31 | The Python `python_decorator` form matches the complete decorator node, `@` included, of `@implements("FR-001-AC-1", "FR-001-AC-2")` and of `@ix_trace_py.implements(...)`, capturing every quoted id across a trailing comma, line breaks between arguments and an `interface_004-AC-1` id; `re.fullmatch` against the node text is required, and the pattern rejects an unquoted argument, an empty call, another function (`@implements_all(...)`), a renamed import and a lone `implements` word; the pattern is anchored at the start of the candidate, so `re.search` over `@t.implements("X")` finds nothing. | Test |
| FR-004-AC-32 | The TypeScript `typescript_decorator` form fully matches `@implementing("ID", ...)` and `@ixTrace.implementing(...)`, and the `typescript_wrapper` form fully matches the inner call `implementing("ID", ...)` and `ixTrace.implementing(...)`, with the id grammar of AC-31; each rejects an unquoted argument, an empty call, another function and a renamed import, each is anchored at the start of the candidate so `re.search` over `t.implementing("X")` and `@t.implementing("X")` finds nothing, and the two forms appear in the order and with the templates the Behavior section pins. | Test |
| FR-004-AC-33 | A quire coverage run over a fixture tree credits a Python production function written `@implements(...)` and another written `@ix_trace_py.implements(...)`, a TypeScript class, a method, and an arrow-valued `const` wrapped by `implementing(...)(...)` and one by `ixTrace.implementing(...)(...)`, each as production scope with an `implements` relation, and none raises `backed` or any verification evidence count; a renamed import binds nothing. | Test |
| FR-004-AC-34 | A Python `# Implements: FR-001` and a TypeScript `// Implements: FR-001` comment on a production function mint no `implements` relation, and the module declares no Python or TypeScript line-comment form. | Test |
| FR-004-AC-35 | A fixture tree carrying a structural `implements` marker on a test symbol, and a `trace` marker on a production symbol, binds nothing from either, for Python and TypeScript. | Test |
| FR-004-AC-36 | The Rust `Implements:` line-comment form requires `Implements:` before a comma-separated id list and binds no id from a sentence that merely names a requirement. | Test |
| FR-004-AC-37 | `trace_tags.implements` declares for Python only `python-implements-decorator` and for TypeScript only `typescript-implements-decorator` then `typescript-implements-wrapper`, each templated as the Behavior section pins, and no Python or TypeScript line-comment form. | Test |
| FR-004-AC-38 | `trace_tags.formalizes` contains exactly `qsl-formalizes-comment` with `language: qsl`, `syntax: comment`, pattern `^//\s*formalizes:\s*(.*)$`, and template `// formalizes: {ids}`. | Test |
| FR-004-AC-39 | The QSL pattern captures the literal ID list after `// formalizes:`, including comma-separated and repository-qualified IDs. An empty, whitespace-only, or comma-only list produces the corresponding empty or comma-only capture. An absent prefix, extra delimiter, Lean comment prefix, missing colon, or different keyword produces no match. | Test |
| FR-004-AC-40 | QSL forms appear only under `trace_tags.formalizes`. Lean is absent from all three `trace_tags` lists. Form names are unique across those lists. | Test |
| FR-004-AC-41 | `trace_tags` contains only `markers`, `implements`, and `formalizes`. Given QSL and Lean source comments naming the same criterion, loading this manifest and querying the criterion produces one QSL `formalizes` claim and zero Lean, `verifies`, or `implements` claims from those comments. | Test |
| FR-004-AC-42 | The model declares `typed-test-case` (archetype `TC`, `from: frontmatter_id`) and `evaluation-scenario` (archetype `index`, section `Scenarios`, `id_column: Eval`), each `required: false` and `evidence: reference-only`, and the `verification`, `nfr-verification`, `interface-verification` and `anomaly-fix-verification` references target `test-case`, `typed-test-case` and `evaluation-scenario`. | Test |
| FR-004-AC-43 | In a corpus with a `TC` document and an `index` document with a `Scenarios` table, an `FR` `Verification` cell naming the `TC` document's id or the scenario's id resolves, and a cell naming an id neither mints is reported as `dangling-trace-reference`. | Test |
| FR-004-AC-44 | `trace_tags.markers` declares `c-trace-macro` (`language: c`) and `cpp-trace-macro` (`language: cpp`), each with `syntax: c_macro`, template `IX_TRACE({ids});`, the same pattern and no `entry_paths`; the module declares no other marker or `implements` form for C or C++ than these and those of AC-47, and `formalizes` declares none. | Test |
| FR-004-AC-45 | A Unity test registered in `main`, a GoogleTest `TEST` and a CppUTest `TEST` carrying `IX_TRACE` marks above them bind exactly the ids listed, one to 16 in a mark, including the text the template renders, a mark over several lines with a comment inside it, stacked marks, a mark separated from its test by blank lines and a comment, and CRLF line ends. | Test |
| FR-004-AC-46 | On C and C++ tests, a `// trace:` comment, a mark inside a comment, a string literal or a macro definition, an `IX_IMPLEMENTS` mark, another macro name, an argument that is an identifier, a prefixed, escaped or adjacent literal or text that is not one id, 17 ids, a mark in the body and a mark above a declaration each bind nothing; a trailing comma binds nothing and the file is reported as unread; a range in a mark binds nothing and is reported as `range-in-trace-tag`. | Test |
| FR-004-AC-47 | `trace_tags.implements` declares `c-implements-macro` (`language: c`) and `cpp-implements-macro` (`language: cpp`), each with `syntax: c_macro`, template `IX_IMPLEMENTS({ids});` and no `entry_paths`; their pattern is the pattern of `c-trace-macro` with `IX_IMPLEMENTS` in place of `IX_TRACE`. | Test |
| FR-004-AC-48 | A C function, struct, union and enum, and a C++ function, method in a class body, method defined outside it, class, struct, union, enum and namespace, each below its own `IX_IMPLEMENTS` mark, mint an `implements` relation with exactly the ids listed, one or several, including the text the template renders. Neither this code nor a marked C or C++ test mints a `verifies` relation. | Test |
| FR-004-AC-49 | On C and C++ functions, an ordinary comment that names the id, an `// implements:` comment, a mark inside a comment, string literal or body, an `IX_TRACE` mark, another macro name, a literal that is not one id, a mark above a declaration without a body and a mark above a test each mint no `implements` relation; a range in a mark binds nothing and is reported as `range-in-trace-tag`. | Test |
| FR-004-AC-50 | A C or C++ mark binds to the function below it across blank lines, comments and further marks. | Test |
| FR-004-AC-51 | In C and C++, a mark above a `typedef` of an unnamed struct, union or enum binds to the typedef name, and above a `typedef` of a named struct to the name of the struct. A mark above a `typedef` that declares only a pointer or an array of an unnamed struct, union or enum, and in C++ above an unnamed namespace, mints no `implements` relation. | Test |
| FR-004-AC-52 | `ada-trace-comment` and `ada-implements-comment` declare `language: ada`, `syntax: comment`, the templates the Behavior section pins and no `entry_paths`, and their patterns differ only in the keyword. `formalizes` declares no Ada form. | Test |
| FR-004-AC-53 | With a Quire that reads Ada, a `-- trace:` comment directly above an Ada test binds the listed ids, all bare or all quoted, and a `-- implements:` comment directly above a package or subprogram mints an `implements` relation with them. A tag above a blank line, in a trailing comment, in a string literal or in a comment that holds other text binds nothing. | Test |
| FR-004-AC-54 | With a Quire that reads JavaScript, a `trace("ID")` call in a test of a `.js`, `.mjs`, `.cjs`, `.jsx`, `.mts` or `.cts` file binds the id by `ts-trace-helper`, and an `implementing("ID")(fn)` declaration in such a file mints an `implements` relation by `typescript-implements-wrapper`. No trace form declares `language: javascript`. | Test |
| FR-004-AC-55 | `csharp-trace-attribute` and `csharp-implements-attribute` declare `language: csharp`, `syntax: csharp_attribute`, the templates the Behavior section pins and no `entry_paths`, their patterns differ only in the attribute name, and the module declares no other C# form. | Test |
| FR-004-AC-56 | With a Quire that reads C#, a `Trace` attribute on an xUnit, NUnit or MSTest test binds the listed ids, in every spelling the Behavior section allows, alone or in one list with the test attribute, and beside a generic test attribute such as `[TestCase<int>(1)]`. | Test |
| FR-004-AC-57 | With a Quire that reads C#, an `Implements` attribute on a type or a method that is not a test mints an `implements` relation with the listed ids. | Test |
| FR-004-AC-58 | In C#, the same id in a comment, an XML documentation comment, a string or a `#if` branch that no build compiles, an argument that is not a plain string literal, a `Trace` on a method that is not a test and an `Implements` on a test bind nothing. A branch is ruled out only where its condition, or that of an earlier branch, is decided by `true`, `false` and the names the file itself sets with `#define` and `#undef` (quire-rs FR-051-AC-98); an id in any other `#if` branch binds. | Test |
| FR-004-AC-59 | `java-trace-annotation` and `java-implements-annotation` declare `language: java`, `syntax: java_annotation`, the templates the Behavior section pins and no `entry_paths`, their patterns differ only in the annotation name, and the module declares no other Java form. | Test |
| FR-004-AC-60 | With a Quire that reads Java, a `@Trace` annotation on a JUnit test method binds the listed ids, in every spelling the Behavior section allows. | Test |
| FR-004-AC-61 | With a Quire that reads Java, an `@Implements` annotation on a class, record, constructor or method that is not a test mints an `implements` relation with the listed ids. | Test |
| FR-004-AC-62 | In Java, the same id in a comment, a Javadoc comment, a string, a text block or another annotation binds nothing, and so does a mark whose argument is a text block, a constant, a concatenation, a class literal or a named argument, a `@Trace` on a method that is not a test, an `@Implements` on a test and a mark on a field or parameter. | Test |
| FR-004-AC-63 | `go-trace-call` and `go-implements-directive` declare `language: go`, `syntax: go_call` and `syntax: comment`, the templates the Behavior section pins and no `entry_paths`, and the module declares no other Go form. | Test |
| FR-004-AC-64 | With a Quire that reads Go, an `ixtrace.Verifies` call in a test, benchmark or fuzz function binds the listed ids, in every spelling the Behavior section allows, inside closures of that function included. | Test |
| FR-004-AC-65 | With a Quire that reads Go, an `//ix:implements` directive directly above a function, method or type mints an `implements` relation with the listed ids. | Test |
| FR-004-AC-66 | In Go, a call with an argument that is no plain id literal, a renamed import, a `go` or `defer` call, a call outside a test and the same text in a comment or string bind nothing; and so does a directive with a space after `//`, in a block comment, parted by a blank line, trailing code, in a body, or above a `var`, `const`, test or group of several types. | Test |
| FR-004-AC-67 | The `nfr-acceptance-criterion` target declares `required: false`, so an `NFR` whose only table is `Measurement and Evaluation` raises no finding for the absent `Acceptance Criteria` section. | Test |

> **CR-064 note (PLAT-1079, 2026-09-27):** measured against this repository
> before authoring the above, not assumed from the ticket that asked for it.
>
> **The ticket's own premise was wrong in one place, and re-measuring is why
> that matters.** PLAT-1079 states constraints "are a trace target but not an
> obligation source." `manifest.yaml`'s `trace_targets` list carries no
> `constraint`/`-CON-` entry at all — and
> `-CON-` ids named in this repository's own `spec/tests.md` raised
> `dangling-trace-reference` warnings. Constraints were neither a trace target nor an obligation source;
> AC-20 here mints the target and FR-007-AC-15 declares the obligation source
> against it, and both are needed — an obligation source with no matching
> target has no id namespace to mint into (the same "declare both or load
> fails" shape `ObligationSource::target` already requires).
>
> **The other two asks resolve without a new declaration here, ruled
> 2026-09-27.** `-M-` ids need no `trace_targets` entry: quire-rs's computed
> CoverageMatrix (FR-050-AC-47, `agent-ix/quire-rs#494`) reconciles binders
> against every derived obligation as well as every trace target, and
> `nfr-metric` is already a declared obligation source — a second mint path
> for the same id would be the same namespace declared twice. `US` acceptance
> criteria need no declaration at all: the archetype's own template calls its
> only structured section illustrative, not verification criteria, so there
> is nothing normative to mint — a design fact recorded in Known Limits, not
> a gap awaiting an upstream change.

> **CR-065 note (fix round, PLAT-1079, 2026-09-27):** SR-018 and SR-019
> reviewed the draft and found AC-21 as originally drafted unshippable — a
> `document_references` entry with `targets: []` fails module load
> (confirmed against the pinned engine) rather than
> reporting a dangling reference (SR-018 FND-001). The mechanism above
> replaces it: a `lint_rules` `table_column_values` entry, advisory by
> construction, which is also how the severity SR-018 FND-002 asked for is
> stated directly rather than inherited from `dangling-trace-reference`'s
> fixed warning tier. FND-003's count of existing violations is why the rule ships at
> `warning`, not `error` (see Behavior above); FND-004 is why `constraint`
> is now named explicitly in `traces-to`/`inspection-obligation`'s `targets`,
> not left implied; FND-005's contradiction over `interface-verification` is
> resolved by leaving all three verification references untouched and scoping
> the new lint rule to `FR`/`NFR`/`interface` uniformly, rather than
> special-casing one of the three. FND-006 (LOW) is answered in AC-20's own
> wording: `constraint` is evidence-bearing (`source`), not
> `reference-only`.

> **CR-066 note (fix round 2, PLAT-1079, 2026-09-27):** SR-018's disposition
> pass 1 found the fixed rule's `allowed` list still wrong.
> Restricting it to the four IADT classes contradicts FR-007's own CR-005
> guidance to write the precise catalog method (`property-based-testing`,
> `fuzzing`) rather than the class, and quire-rs FR-054-AC-11 already accepts
> either in this same cell for the `acceptance-criterion` obligation's
> `method_column` — an author following FR-007 would have been warned by
> FR-004 for doing exactly what FR-007 asked (FND-007). AC-21/AC-22 above fix
> it: `allowed` is classes ∪ catalog keys, asserted equal by a test rather than
> re-typed as a second list, and `Eval`/`Manual` stay out because they are
> `test_type` values, not catalog method ids.
>
> **FND-008: this was never only this module's rule to add.**
> `spec-artifacts-iso` already declares `ac-verification-method` over the same
> archetypes, section and column, with an admitted `TC-\d+` annotation the
> rule above rejects — `lint_rules` merge across every loaded module, so a
> released default module set carrying both contracts is not two opinions, it
> is one column two modules disagree about. This module owns the correction
> because it already owns the two other things reading that cell — the
> `verification_catalog` (FR-007) and the obligation sources over it
> (FR-007-AC-8/AC-15) — so the lint rule is a third read of a cell this module
> already governs, not new territory. **PLAT-1085** removes `iso`'s rule and
> the `TC-…` annotation from its StR sibling rule; PLAT-1085 and this module's
> release ship together, so no released default module set ever carries both.
>
> **FND-009 (LOW):** the sweep and the promotion now have names —
> **PLAT-1081** (sweep) and **PLAT-1082** (promotion) — in place of "the
> epic's own sweep ticket."

> **CR-032 note (2026-08-20):** this module now **declares**
> `traceability.source_exclude` (quire-rs FR-050-AC-22 / CR-085,
> `agent-ix/quire-rs#199`).
>
> Three globs, all anchored at a fixture directory:
> `tests/fixtures/**`, `tests_integration/fixtures/**`, `fixtures/**`.
>
> **`tests/**` must never appear on this key**, and the distinction is the whole
> reason it is a separate key from `exclude`. The `exclude:` globs on the trace
> targets below *do* cover `tests/**`, because that is where **documents** must
> not be read from. `source_exclude` is the other root, and the majority of any
> repository's trace markers live under `tests/` — 194 of quire-rs's own ~458. A
> well-meaning harmonisation of the two lists would delete the evidence tree and
> read as an ecosystem-wide coverage collapse.
>
> **The release ordering is a hard edge, and it demonstrated itself.**
> `TraceabilityModel` is `#[serde(deny_unknown_fields)]`, so an engine that does
> not know the key does not ignore it — **module load fails**, for every command
> that loads the module set. Declaring it against the previously-installed
> toolchain turned 38 of this repository's 81 tests red with
> `unknown field 'source_exclude'`. The chain is therefore engine → **every**
> consumer → module, and it has four hops rather than the three the plan
> assumed: `quire-rs`, then **both** `quire-cli` (the binary
> `subprocess` tests shell out to) and the `quire` **Python wheel** (which
> `testmatrix_sweep.py` imports), then `spec-artifacts-iso` for the
> `additionalProperties: false` schema gate, and only then this module.

> **CR-031 note (2026-08-20):** cross-reference only — the status **vocabulary
> declared here is unchanged**. What changed is that FR-003's `column_patterns`
> contract has stopped admitting `⚠️`, a marker this model never classed.
>
> Recorded here because this file owns the `traceability:` block that was the
> source of truth all along, and because the divergence ran in the direction
> nothing checked: the contract admitted a superset. The guard in
> `test_column_vocabularies_have_one_source` is now bidirectional, so a future
> marker added to either side without the other fails at test time rather than
> becoming invisible at rollup time.

> **CR-028 note (2026-08-19):** the module declares `trace_tags.implements`
> (quire-rs FR-062) — the marker forms that bind **production** code to the
> requirement it is about.
>
> **What was missing.** `verifies` links an evidence symbol to a trace id.
> Nothing linked a requirement to the code that implements it, so mutation
> scoping (quoin FR-039) had no file set to mutate. Some
> functional requirements had no mutable target, for one reason: every symbol
> verifying them lives in `tests/`. Reach correlated with **test placement**, not with
> requirement quality (quire-rs CR-071).
>
> **Why a second list and not a flag.** quire-rs CR-061 stopped `verifies`
> binding production symbols precisely because a doc comment in `src/foo.rs`
> that merely *cites* `FR-053-AC-1` would otherwise count as evidence backing
> it. Widening `verifies` was the wrong fix and so is a shared list with a
> discriminator, which puts one typo between scope and evidence. Two lists, two
> relation types, and complementary symbol kinds — `markers` bind only
> test/benchmark/fuzz symbols, `implements` only functions and containers — so a
> mis-declared form binds **nothing** rather than the wrong thing.
>
> **A comment form, not an attribute.** `#[implements("…")]` would need a proc
> macro in every consuming crate, and the point is to annotate production code
> that already exists. `attached_source` spans the leading comment block, so a
> line above the item binds to it. Comma lists, same grammar as the `Trace:`
> forms, because authors already write them that way.
>
> **Criterion ids are admitted** (`FR-001-AC-1`, not only `FR-001`). Scoping
> truncates to the requirement trivially, whereas rejecting the shape would make
> a plausibly-authored marker bind nothing silently — the failure this whole
> programme keeps finding.
>
> **Ordering, and the defect it exposed.** This cannot ship against an engine
> that predates the fix: the engine minted the relation and
> carried it into `coverage --json`, but the forms a *module* declared were
> dropped between the manifest and the binding — `merge_traceability` and
> `TraceabilityModel::is_empty` are hand-maintained per-field functions and
> neither listed the key. Declaring this block is what surfaced it (quire-rs
> CR-081); against such an engine the declaration loads and mints nothing.

> **PLAT-1181 consumer adoption:** the Rust attribute form declares
> `syntax: rust_attribute`; only complete outer attributes associated with
> their actual production declaration are eligible. The module still owns
> the pattern/template, and comment forms retain their existing behavior.
> Text-shaped examples create no scope; the adverse control has no xfail.
>
> **IR-868 addition to CR-028 (2026-10-26):** `ix-trace-rs` supplies the
> compile-checked `#[implements("ID1", "ID2")]` proc macro. The module adds
> this Rust production-scope form while retaining the existing Rust
> `Implements:` line-comment form and the Python and TypeScript line-comment
> forms. Scope remains distinct from test evidence. Existing Rust comment
> consumers keep their scope; retiring that form requires a later consumer
> decision. The attribute also admits `interface_004-AC-1` as a quoted literal.

> **PLAT-866:** Python and TypeScript production scope is
> structural only, reversing the IR-868 note above where it kept their comment
> forms; the Rust comment form is unchanged.

> **CR-062 note (2026-08-17):** FR-004-AC-2 **reverses**: every entry is now
> archetype-bound and `document:` is gone, because quire-rs deleted the form
> (agent-ix/quire-rs#74). Both halves of the original justification changed.
>
> The first half is simply void: the corpus walk no longer skips `tests.md`
> (type-driven membership, quire-rs#73), so archetype binding sees the
> canonical matrix. The second half — archetype binding admits matrices that are
> test data — is still true, and is answered by `exclude:` rather than by path
> enumeration. That is why AC-9 now covers the matrix entries as well, and why
> the exclusion is asserted rather than assumed: dropping it readmits the
> phantom ids from `tests/fixtures/testmatrix/*.md`, which would be reported
> "backed".
>
> Enumeration was the cost nobody had priced. Three entries per table kind, one
> per filename the ecosystem happens to use, reaching nothing nested. Collapsing
> nine declarations to three removes the dead trace tags that nested module
> matrices produced. Rebinding only `test-case` would leave some: `traces-to`
> and `functional-coverage` were path-bound too and could not read the nested
> matrices they describe, which is why all three collapse together.
>
> One ecosystem precondition had to land first, and it is the reason this is not
> a pure win on its own: a **mistyped** matrix now mints nothing, where under
> path binding frontmatter was irrelevant. Matrices declaring `type: index`
> while carrying a Test Case Summary had to be corrected first.

> **CR-025 note (2026-08-15):** FR-004-AC-6 was already the right gate and this
> declaration failed it — outside this repository. TC-033 measures `quire
> coverage` over **this** repo, whose fixtures are Test Matrices, and matrix
> targets are path-bound, so nothing typed `FR`/`NFR` was ever in reach here.
>
> **The claim that justified the omission was false.** The manifest and this
> requirement both stated that no fixture in the ecosystem is typed `FR`/`NFR`.
> Fixtures typed `FR`/`NFR` under a test tree minted phantom criterion ids
> into the denominator; nothing real was excluded, and the damage was
> denominator inflation, not a false green. Some such fixtures sit under
> `tests_integration/`, which `tests/**` alone never covers; the declared
> exclusion covers both conventions so a later Acceptance Criteria table in one
> cannot mint silently.
>
> AC-9 exists because AC-6 is only checkable where the phantom happens to
> land. A declaration-level assertion holds in every consuming repository,
> including ones this suite never runs in.

> **CR-002 note (2026-08-14):** A status lie is a row claiming evidence it does
> not have. A row verified by an agent-behaviour eval or by a manual step cannot
> have that evidence — neither produces a symbol a trace tag could attach to —
> so reporting it as a lie asserts something its own declared method makes
> impossible. In `quoin`, most status lies were eval rows
> (agent-ix/quoin#65).
>
> `no_source_symbol` names the values that are exempt, and `test_type_column`
> names the column they are read from. The engine withdraws the lie and nothing
> else: the row stays in `unbacked_rows` and the backed/total counts are
> untouched (quire-rs FR-050-AC-16).
>
> `Static`, `Benchmark` and `Compile` are deliberately **not** exempt. Each is
> usually asserted by real code — this repo's own static boundary audit is a
> test — so exempting them would hide overclaims rather than explain them.
>
> **Ordering:** this could not ship before the engine learned the keys.
> `ColumnVocabularies` is `deny_unknown_fields`, so declaring the keys against an
> older engine fails module load outright and took this repo's own tests
> with it.

> **CR-063 note (2026-09-18):** `interface-acceptance-criterion` (quire-rs#460)
> shipped in one PR and this follow-up review round closes it out in the same
> PR, rather than a second one, per the finding rather than the plan.
>
> **`required: false`, BLOCKING.** `required` defaults to `true`
> (quire-rs `traceability.rs`), and the SOA `interface` template has no
> Acceptance Criteria section on most interface documents — so the declared
> (implicit) default raised a false `section-matches-nothing` on every
> ordinary interface doc. With `required: false`
> that false diagnostic is gone.
>
> The two `interface_004-AC-*` ids kept minting throughout — `required` gates
> the section-absent diagnostic, not the target itself.
>
> **The comment above the target cited the wrong mechanism and the wrong
> precedent**, corrected in place rather than left to mislead the next reader:
> the archetype match is a raw frontmatter `type:` string compare
> (quire-rs `src/corpus/declared_tables.rs::scan`), not a merged-registry
> lookup, and the real cross-module precedent is `FR`/`NFR`/`StR` — declared by
> `spec-artifacts-iso`, a different module — not `suite`/`inspection`, which
> this module declares itself and so binds same-module.
>
> **The underscore-object-id shape (`interface_004-AC-1`) now works everywhere
> an `FR`/`NFR` acceptance-criterion id already does**, proven with
> `quire coverage --module <scratch copy>` over a throwaway fixture rather than
> ~/.ix/filament/modules:
>
> - `inspection-obligation` and `traces-to` matched only the trailing `AC-1`
>   before — a wrong partial bind — because their KIND class admitted only
>   2–4 letters followed by a hyphen. Both now alternate that BASE token with
>   a generic underscore-object shape and add
>   `interface-acceptance-criterion` to `targets`.
> - The TestMatrix `Traces To` `column_patterns` check rejected
>   `interface_004-AC-1` outright (anchored, hyphen-only KIND); widened the
>   same way.
> - The `implements` comment and `Implements:` forms admit it too, by adding
>   the same alternative alongside their `TC|IT|FR|NFR|StR|US` enum.
> - `interface-verification` is new, mirroring `verification`/
>   `nfr-verification`, so a stale `TC` id in an interface document's
>   `Verification` cell is reported rather than silently unchecked.
>
> **The PR's own "unbacked" claim was wrong.** QSpec already tags
> `tests/checked_package_v2.rs:5642` with `#[trace("TC-233",
> "interface-004-AC-1")]` — hyphenated, not the declared underscore shape —
> which the engine's near-miss diagnostic (`untracked-id-near-miss`) flags as
> the same id written twice, differing only in separator. It does not bind:
> `backed_trace_ids()` is an exact string match, and `interface-004-AC-1` !=
> `interface_004-AC-1`. QSpec#110 retags it to the underscore spelling, which
> then binds by exact match.
>
> FR-004-AC-19, TC-147.

## Dependencies

- **Upstream**: [FR-001](./FR-001-module-manifest-activates.md),
  [FR-003](./FR-003-testmatrix-body-extraction.md), quire-rs
  [FR-050](ix://agent-ix/quire-rs/spec/functional/FR-050) (coverage rollup),
  [FR-051](ix://agent-ix/quire-rs/spec/functional/FR-051) (source symbol
  extraction + trace tags) and quire-rs FR-036 (declarative `lint_rules`,
  `table_column_values`) for AC-21, and quire-rs
  [FR-094](ix://agent-ix/quire-rs/spec/functional/FR-094) (the `formalizes`
  relation and diagnostics for QSL source comments and exported Lean bindings) for
  AC-38..AC-41
- **Ships with (PLAT-1085, spec-artifacts-iso)**: removal of `iso`'s
  conflicting `ac-verification-method` lint rule and the `TC-…` annotation on
  its StR sibling rule. Neither module releases this contract alone.
- **Downstream**: the quoin `gap-analysis` wiring, which reads the rollup rather
  than grepping for tags

## Known Limits

Recorded rather than papered over:

- The Rust attribute form requires the `syntax: rust_attribute` capability
  delivered by quire-rs #566 (PLAT-1181). The syntax guard is mandatory:
  a regex alone cannot distinguish Rust attributes from comment or string
  data. Consumer CLI and Python-wheel qualification remains required before
  release; unsupported engines must refuse the declaration rather than
  silently falling back to text matching.
- `US` acceptance criteria are authored as a bullet list and `declared_tables`
  reads tables only; `StR` criteria are validated by review, not by a test.
  Neither is minted — a denominator nothing can satisfy is noise, not rigour.
  **Ruled on PLAT-1079** (2026-09-27), not merely deferred: `US`'s only
  structured content is `## Acceptance Examples (Illustrative)`
  (`spec-artifacts-iso`, `section_body` under that heading — unstructured
  prose carrying `### [US-NNN-EX-N] …` H3 headings, not a table). Both that
  archetype's own comment and this repository's own `US-001`/`US-002`
  (`spec/usecase/`) state the examples are **"illustrative only — not test
  cases and not verification criteria."** There is therefore nothing
  normative to mint: `US` gets no `trace_targets` entry and no obligation
  source, by design, not as a gap awaiting an upstream capability. If a
  future `US` archetype revision ever adds a normative acceptance-criteria
  table distinct from the illustrative examples, that is a
  `spec-artifacts-iso` decision to make first; nothing here depends on it or
  requests it.
- NFR metric rows (the `## Measurement and Evaluation` table `nfr-metric`
  obligation source mints, `{document}-M-{row}`) are an obligation source and
  **stay** that way — they are not also declared as a `trace_targets` entry,
  and PLAT-1079's ask for one is not needed. **Ruled on PLAT-1079**
  (2026-09-27): quire-rs's computed CoverageMatrix (FR-050-AC-47,
  `agent-ix/quire-rs#494`) reconciles binders against every declared
  **trace target and every derived obligation** — the obligation set already
  includes `nfr-metric`, so a test tagging `NFR-012-M-1` binds to the
  obligation id the same way any other criterion's trace tag binds to its
  obligation. `TraceTarget` needing no `id_format` synthetic-id mode of its
  own is the reason a second mint path was never required: the obligation
  *is* the referenceable id here, and a trace target would have minted the
  same id space twice under two names.
- The two CR-017 authoring shorthands the shape contract admits — continuation
  (`FR-001-AC-2, -AC-3`) and slash enumeration (`FR-016-AC-1/2/3`) — are not
  expanded by the engine, so such a cell contributes its first token only.
- Most `Verification` cells carry no test id: a sweep over quire-rs, quoin and
  this repo found 285 bare `Test` against 99 `Test (TC-nnn)`. Those rows are
  answerable for their own criterion id instead.
