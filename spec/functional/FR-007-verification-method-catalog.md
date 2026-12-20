---
id: FR-007
title: "Verification-method catalog: the 29119-4 method registry as module data"
type: FR
relationships:
  - target: "ix://agent-ix/quire-rs/FR-054"
    type: "implements"
  - target: "ix://agent-ix/quire-rs/FR-053"
    type: "references"
---
# FR-007: Verification-method catalog: the 29119-4 method registry as module data

## Description

This module **SHALL** declare the `verification_catalog` block — the
machine-readable answer to *"how should this requirement be verified"* — as
module data conforming to the shape quire-rs
[FR-054](ix://agent-ix/quire-rs/FR-054) defines.

Choosing how a requirement gets verified is the core of a testing plan, and
until now that knowledge was prose in three disconnected places: the ISO 29148
`Inspection | Analysis | Demonstration | Test` set lived only inside two
`spec-artifacts-iso` lint rules; test techniques lived in
`traceability.vocabularies.test_type`; and quoin's `spec-evidence-analysis`
skill assigned a method per requirement from a **skill-local prose table that no
manifest declared and no code read**. Nothing could advise a method, and nothing
could check that a chosen one was honoured.

### Verification methods

The catalog contains 35 methods. It includes every technique the ADR-0011
survey dispositioned as a catalog entry and the techniques added through
subsequent corpus reviews.

| Class | Methods |
|---|---|
| **Test** (22) | unit, integration, e2e, property-based, metamorphic, differential, model-based generation, combinatorial t-way, mutation, fuzzing, grammar-based fuzzing, BDD/spec-by-example, contract testing, design-by-contract, runtime monitoring, deterministic simulation, fault injection, performance benchmarking, golden/approval, negative/abuse, DAST, IAST |
| **Analysis** (9) | concolic/symbolic, SAST, SCA/SBOM, architecture conformance, compile-time check, dynamic analysis (sanitizers), static quality (5055), formal analysis (SMT), temporal model checking |
| **Inspection** (1) | inspection |
| **Demonstration** (3) | demonstration, agent-behaviour evaluation, downstream consumer revalidation |

### Evidence kind is method-class-shaped, never per-tool

`evidence_kind` is drawn from the declared `test_type` vocabulary — the **same**
vocabulary the Test Matrix `Type` column and the suite registry's `Evidence
Kind` use. The **tool** lives in the suite registry's own `tool` column, so
semgrep, an SBOM generator and a DAST scanner need no vocabulary entries of
their own. Without that split, every adapter quoin adds
(agent-ix/quoin#91) would push a new term into a vocabulary three other things
already read.

> **Restated, not referenced — a known debt.** `evidence_kind` repeats values
> that `traceability.vocabularies.test_type` already declares, because
> `from_vocabulary` does not exist: quire-rs#133's Specify pass deferred it
> (agent-ix/quire-rs#146) since resolving a vocabulary reference has to happen
> after the cross-module merge, which is a public-API change on the validation
> path. This is the third copy of one vocabulary, and the reconciliation
> agent-ix/spec-artifacts-process#35 asked for is therefore **partial**: the
> catalog single-sources the *method* axis for consumers, via quire-rs's derived
> `verification_method` / `verification_class` lookups, but the *kind* axis is
> still three literal lists kept honest by a test.

### The obligation sources ship here too

quire-rs FR-053 derives obligations from rows a **module** declares. Without a
declaration the machinery is inert: it ships, runs, and derives nothing.
Sources declared today: the `FR`, `NFR` and `interface` acceptance-criterion
targets, the NFR `Measurement and Evaluation` table (whose rows carry no id of
their own), and the `FR` `## Configuration Dimensions` table (one obligation
per table, not per row). PLAT-1079 adds a sixth — the `FR` `## Constraints`
table, whose rows are a trace target ([FR-004](./FR-004-traceability-declaration.md)
AC-20) but, until now, stated no obligation: a `-CON-` row never entered the
obligation set, so the evidence store had nothing to discharge it against.

> **Found end-to-end, not by inspection.** `quoin evidence record` against a
> real repository bound **nothing** and reported every trace id as unmatched,
> because no module stated an obligation for the criteria those tests were
> tagged against. The engine was correct and the ecosystem was silent.

### Applicability rules are this module's axes, not the engine's

The engine stores and surfaces `applicability` and interprets none of it
(FR-054-CON-2). This module uses `property_shapes` (the FR-052 shapes),
`characteristics` (requirement traits like `temporal`, `reliability`,
`untrusted-input`), and `object_types` (declared object types such as
`attack_surface`). An advisor matches them; nothing here does.

That is what makes the interesting recommendations possible: an `attack_surface`
object present suggests DAST, temporal phrasing suggests runtime monitoring or
model checking, a reliability NFR suggests fault injection, and a concurrency
property shape suggests deterministic simulation. None of those are reachable
from `Verification: Test` defaulted by habit.

## Inputs

- The ADR-0011 technique disposition table (agent-ix/quire-rs#81)
- The declared `traceability.vocabularies.test_type` vocabulary

## Outputs

- A merged `verification_catalog` readable through `Registry::verification_catalog()`
- The derived `verification_method` and `verification_class` vocabularies

## Behavior

- Every entry **SHALL** declare `name`, `class` and `definition`; the engine
  fails module load on an empty one.
- `class` **SHALL** be one of the ISO 29148 IADT values. The engine does not
  enforce this — it treats `class` as a free string so another module may
  classify differently — so it is this module's contract to keep, and its test's
  job to check.
- `evidence_kind` **SHALL** be a member of the declared `test_type` vocabulary.
- Every entry **SHALL** declare at least one `applicability` rule, because an
  entry no rule can ever select is a definition, not a catalog entry.
- The catalog **SHALL NOT** name a tool in `evidence_kind`, `class` or an
  applicability rule. Tools appear only in `tooling`, which is documentation.
- The catalog **SHALL NOT** carry a **cadence** as a method. *When* a check runs
  — on every push, nightly, at release — is the suite registry's schedule, and a
  `CI Gate` entry would let one axis stand in for the other.

### Paired verification

Differential testing executes the same input projection against identified
implementations or executable oracles and compares structured observations
under a declared relation. A retained input corpus can supply the projection.
Agreement applies to the observed cases and relation. An independent oracle
claim requires independent evidence about the oracle. Property testing asserts
an invariant over inputs, metamorphic testing compares transformed executions,
and integration testing exercises actual component boundaries. A run can
perform more than one technique when it meets each technique's conditions.

Downstream consumer revalidation compares validation findings for the same
nonempty document population at a recorded external consumer revision under
baseline and candidate module versions. The validator and other inputs are
held fixed. Findings shared by both runs belong to the baseline context.
Missing or changed measured populations prevent a compatibility conclusion.

Quoin FR-031 owns the advisor facts that select these methods. Execution,
comparison relations, oracle independence and evidence sufficiency belong to
the consumers performing verification.

### What a `Method` cell should say (CR-005)

quire-rs FR-054-AC-11 began reporting a declared method this catalog does not
carry, and a sweep of the corpus showed it reaching for four different
things in one column. Most named something the catalog already had:

| what the cell said | what it is | write instead |
|---|---|---|
| `Proptest`, `` `cargo-mutants` ``, `Criterion Benchmark`, `Load Benchmark`, `Criterion / pytest-benchmark`, `Fuzz Run`, `loom Exhaustive Interleaving` | a **tool** | the method it implements — `property-based-testing`, `mutation-testing`, `performance-benchmarking`, `fuzzing`, `deterministic-simulation`. The tool goes in the entry's `tooling`. |
| `Unit Test`, `Integration Test`, `Snapshot Test`, `Static Analysis`, `Static Inspection` | a **class synonym** or an evidence kind | the method — `unit-testing`, `integration-testing`, `golden-approval-testing`, `static-quality`, `inspection`. |
| `CI Gate`, `Scheduled CI Gate` | a **cadence** | the method actually being run (`static-quality` for a lint script's exit status, `sca-sbom` for `cargo deny check licenses`). The schedule belongs to the suite. |

The remainder were real: the corpus was verifying by means this catalog had
no word for, and they are added rather than forced into a near neighbour
(FR-007-AC-9).

- **`compile-time-check`** — the property is encoded so a violation does not
  build. `#![forbid(unsafe_code)]` is not `static-quality` measuring a weakness
  over source, and not `design-by-contract` checking an executable annotation
  wherever it runs; there is nothing to run.
- **`dynamic-analysis-sanitizer`** — TSAN, ASAN, Miri. Not `static-quality`
  (it executes), not `fuzzing` (it generates no input), not `fault-injection`
  (it induces nothing). The catalog had **no dynamic-analysis entry at all**,
  which is a real hole in a 29119-4-shaped registry.

### Criticality is not an acceptance-criterion fact here (CR-005)

This module declares no `criticality_column`, so every obligation the ecosystem
derives carries none. That is the arrangement quire-rs
[FR-053](ix://agent-ix/quire-rs/FR-053) already specifies — *"criticality is
genuinely optional today … declaring one is a module's choice rather than a
precondition for obligations to exist at all"* — not a gap this module left.

The ISO acceptance-criteria contract asserts exactly
`ID | Criteria | Verification` with no `optional_columns`, so the column cannot
be authored without a `spec-artifacts-iso` change; `Priority` exists only on the
Test Matrix row (`P0`..`P4`), where it rates the **test** rather than the
requirement. A consumer **SHALL NOT** assume any obligation carries a
criticality: a rule keyed on one is inert, and inert is better than silently
wrong.

### The one source whose arity is not one-per-row

Every other obligation source mints one obligation per row: an acceptance
criterion states one obligation, an NFR metric row states one. A
**configuration-dimensions** table does not. It states a *space* —
`features(default|python|wasm)` crossed with `target(linux|wasm32)`, minus
whatever cannot co-exist — and the obligation is about the **interaction** of
its rows. No single row can carry that, so the table mints exactly one
(quire-rs FR-061).

`strength: 2` is pairwise. Published evidence puts most configuration-space
defects in pairs, and 3-way multiplies the target for a return nobody in this
ecosystem has measured. The engine knows no default; a module wanting more says
so.

**This declaration is why quire-rs FR-061 and quoin FR-035 can fire at all.**
Both shipped in ADR-0011 Phase 2 wave D against a `module-manifest.schema.json`
that rejected the key, so zero combinatorial obligations existed anywhere —
the third instance of the engine-before-module ordering gap in that program.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-007-AC-1 | The manifest declares a `verification_catalog` whose entries cover every technique the ADR-0011 survey dispositioned as a catalog entry, across all four IADT classes. | Test |
| FR-007-AC-2 | Every entry declares a non-empty `name`, `class` and `definition`, and every `class` is one of `Inspection`, `Analysis`, `Demonstration`, `Test`. | Test |
| FR-007-AC-3 | Every `evidence_kind` is a member of the declared `test_type` vocabulary, so the catalog, the Test Matrix and the suite registry cannot disagree about what a kind means. | Test |
| FR-007-AC-4 | Every entry declares at least one applicability rule, and the rule names are drawn from this module's declared axes rather than being invented per entry. | Test |
| FR-007-AC-5 | The engine loads the manifest and exposes all entries through `Registry::verification_catalog()`, with applicability rules carried verbatim. | Test |
| FR-007-AC-6 | The derived `verification_class` vocabulary is exactly the four IADT values, and the derived `verification_method` vocabulary is exactly the catalog keys. | Test |
| FR-007-AC-7 | The methods that mint no source symbol — inspection, demonstration, agent-behaviour evaluation — carry an evidence kind in the declared `no_source_symbol` set, so a row verified that way is never reported as a status lie. | Test |
| FR-007-AC-8 | The traceability model declares the ecosystem's obligation sources — the three acceptance-criterion targets (`FR`, `NFR`, `interface`; quire-rs#460 added the third), the NFR measurement table, and the configuration-dimensions table — so quire-rs FR-053 derives obligations rather than shipping inert. | Test |
| FR-007-AC-12 | The configuration-matrix source declares `combinatorial`, so a `## Configuration Dimensions` table mints ONE obligation for the whole table rather than one per row (quire-rs FR-061). It declares an exclusions column, because a space with forbidden combinations and no way to state them demands coverage of combinations that cannot exist. | Test |
| FR-007-AC-13 | No method declares `path-sensitive` or `hard-to-reach-branch`. Both name the implementation's control flow, which no specification states and no fact source can read, and a method keyed only on them can never be recommended. | Test |
| FR-007-AC-14 | No method declares `surviving-mutants` or `suite-quality-unknown`. Both were considered and rejected — the first names one tool's artifact, the second over-claims and names the wrong subject — and the axis is method-class-shaped, as `evidence_kind` is (CR-015). | Test |
| FR-007-AC-16 | No method declares `instrumented`. It names a fact about the test environment — whether the subject happens to run under an IAST agent — not a property of the requirement, and nothing in the advisor produces it. `iast` stays reachable through `security` and `attack_surface`. | Test |
| FR-007-AC-9 | The catalog carries a method for verifying a property at **compile time** (a violation does not build) and one for **dynamic analysis under an instrumented runtime** (sanitizers). Neither is expressible as static analysis, executable contracts or fuzzing, and the first corpus sweep found both in use with no catalog word for them. | Test |
| FR-007-AC-10 | No catalog entry names a **tool**, a **class synonym** or a **cadence** as a method: a tool belongs in the entry's `tooling`, a class is already the `class` axis, and when a check runs belongs to the suite registry's schedule. | Test |
| FR-007-AC-11 | The presence of a declared object type is an applicability signal: `attack_surface`/`threat` advise the security methods and `hazard`/`failure_mode` advise `fault-injection`. Every object type any entry advises on is one a `spec-objects-*` module actually declares — a typo is a rule that silently never fires. | Test |
| FR-007-AC-15 | A `constraint` obligation source is declared: `target: constraint` (the [FR-004](./FR-004-traceability-declaration.md) AC-20 trace target), `statement_column: Constraint`, `method_column: Validation` — the exact `ID \| Constraint \| Type \| Validation` shape this repository's own `## Constraints` tables already carry. `quoin evidence record` (or `quire coverage --json`'s obligation listing) over this repository lists `FR-NNN-CON-N` obligations where none existed before. | Test |
| FR-007-AC-17 | The `acceptance-criterion` and `nfr-acceptance-criterion` obligation sources declare `criticality_field: criticality`, so, of the sources derived from a requirement, only those two carry the rating (the `constraint`, `nfr-metric` and `configuration-matrix` sources declare no `criticality_field`, and rate nothing), and `quire coverage --json` carries a requirement's `criticality` frontmatter value on each of its criterion obligations (quire-rs [FR-053](ix://agent-ix/quire-rs/FR-053)); a requirement stating none yields obligations with no `criticality`, never a default. | Test |
| FR-007-AC-18 | The catalog exports `differential-testing` as `Test` with `Property` evidence, `cross-implementation-comparison` applicability and tooling `[proptest, cargo test]`. In advice, a paired cross-implementation observation comparison selects it with its catalog metadata and matched reason. Property-only, metamorphic-only, integration-only, golden-output and self-comparison obligations omit it. | Test |
| FR-007-AC-19 | The catalog exports `downstream-consumer-revalidation` as `Demonstration` with `Demonstration` evidence, `downstream-consumer-comparison` applicability and tooling `[quire validate]`. Advice on a named external consumer population and paired module-version finding comparison selects it with its catalog metadata and matched reason, agrees with the authored `Demonstration`, and remains conclusive. Count-only, named-dependency and same-repository controls omit it. | Test |
| FR-007-AC-20 | The published module manifest exports both method entries exactly as the source declares them and retains the existing method declarations. Quire coverage recognizes both precise method IDs on authored obligations. | Test |

> **CR-035 note (2026-09-27, SR-019 FND-001):** AC-9, AC-10, AC-11 and the new
> AC-15 are moved into this table. They previously sat in a second, headerless
> `|`-row block below the CR-029 blockquote — a blank line and a blockquote
> break markdown table continuity, so the extractor read them as no table at
> all (`declared_tables` requires a header + separator row) and every one of
> the four was `dangling-trace-reference`, invisible to `quire coverage
> --json`'s `minted_targets`/`obligations`. Measured before this move:
> `quire coverage --json` had no `FR-007-AC-9`, `-AC-10`, `-AC-11` or `-AC-15`
> in either list; `quire validate` reported each dangling from its own TC row.
> Same defect, same fix, four rows — AC-9/10/11 were not new to this PR, but
> leaving them broken while adding a fifth orphan to the same broken block
> would have been fixing nothing.

> **CR-029 note (concolic execution becomes reachable — 2026-08-19):**
> `concolic-execution` was keyed on `path-sensitive` and `hard-to-reach-branch`,
> and **nothing could produce either**. Both describe the *implementation's*
> control flow; a specification states what the system must do, never that a
> branch behind it is hard to reach. Measured across this catalog, it was the
> last of 33 methods no requirement could elicit (agent-ix/quoin#128).
>
> **The re-key follows how the technique is actually reached.** Nobody starts
> there — it path-explodes and it is slow. The industrial pattern is *hybrid
> fuzzing*: fuzz until the coverage curve flattens, hand the stuck branches to a
> solver, feed the solved inputs back as seeds (Driller 2016, then QSYM, SymCC,
> Fuzzolic). Four documented reasons people reach for it, and each is observable:
>
> | Reason | How it is observed |
> |---|---|
> | the fuzzer stopped finding branches | `fault-detection-unmeasured` / `fault-detection-failed`, from the evidence store |
> | a safety standard mandates path coverage — DO-178C Level A MC/DC, ISO 26262 ASIL D, IEC 62304 Class C | `high-criticality`, from the obligation's own value |
> | constant-time code, no secret-dependent branch | `secret-dependent-branch`, stated in the requirement |
> | equivalence with a reference implementation over all inputs | `reference-equivalence`, stated in the requirement |
>
> plus `magic-value-comparison` — a checksum, CRC, HMAC or magic number, the
> classic wall a fuzzer cannot climb — and `structured-input`.
>
> **The evidence pair is not called `surviving-mutants`.** That would name
> mutation testing's artifact, and this method reads the same signal while
> producing no mutants — the reasoning that made `evidence_kind`
> method-class-shaped rather than per-tool (CR-015). `suite-quality-unknown` is
> renamed to `fault-detection-unmeasured` for the same discipline: "quality"
> over-claimed and "suite" named the wrong subject. It was declared once and
> produced by nothing, so the rename was free; it will not be once it fires.
>
> **Deliberately absent: a `fuzz-plateau` value**, which is the literal Driller
> trigger. Nothing records coverage over time, and inventing a proxy is the
> CR-014 failure — an open set whose membership had to be judged rather than
> read.
>
> **What the entry still cannot say** is that it is an escalation of last
> resort. `advise` ranks by how many rules matched, so this now outranks
> `unit-testing` on a statement matching two of the above with nothing marking
> the difference. Filed as agent-ix/quire-rs#190; until it lands, the guidance
> lives in quoin's `spec-evidence-analysis` and `spec-fuzz` skills — which is
> the skill-local-prose arrangement ADR-0011 moved away from, recorded as a debt
> rather than left to be rediscovered.
>
> **AC-13 and AC-14 are denylists, and that is a deliberate limit.** Two general
> forms of AC-14 were written and both were worse than nothing. "Does a declared
> tool name appear inside the value" passes `surviving-mutants` cleanly, because
> no tool is called *mutants*. Reversed — "does a stem of the value appear inside
> a tool name" — it fires on `cross` in `crosshair` and `fault` in
> `fs-fault-injection`. Deciding whether a name is per-tool is a judgement, and a
> check that needs judgement is the CR-014 failure this catalogue keeps citing.
> So the principle is stated here and enforced in review; the tests guard the
> specific mistakes rather than pretending to guard the class.

> **CR-006 note (PLAT-1079, 2026-09-27):** a `-CON-` row is a normative
> constraint, not documentation, and it was silently excluded from the
> obligation set FR-053 derives — the same "declared but not wired" gap
> AC-8's finding already established for acceptance criteria, found again
> for constraints because nobody had asked the question of this table
> specifically. `statement_column`/`method_column` name the same two columns
> `acceptance-criterion` already reads under different headers (`Criteria`/
> `Verification` there, `Constraint`/`Validation` here) — no new row shape,
> a row shape FR-053 already defines, applied to the sixth declared source.
> Matrix: TC-150.
>
> **User-story acceptance criteria are not added as a seventh obligation
> source here, by design, ruled 2026-09-27.** [FR-004](./FR-004-traceability-declaration.md)'s
> Known Limits records why: `US` carries no normative acceptance-criteria
> table, only illustrative examples its own archetype disclaims as
> non-verification, so there is no `target` to declare an obligation against
> and no `statement_column`/`method_column` pair to read. This is a design
> fact about the `US` archetype, not a gap this module is waiting on an
> upstream change to close.
>
> **Nor is `-M-` given a second obligation source or a trace target.** It
> already has one (`nfr-metric`), and quire-rs's computed CoverageMatrix
> (FR-050-AC-47, `agent-ix/quire-rs#494`) reconciles binders against the full
> derived obligation set, not only against declared trace targets — so a test
> tagging `NFR-012-M-1` binds through the obligation already declared here.

## Dependencies

- **Upstream**: quire-rs [FR-054](ix://agent-ix/quire-rs/FR-054) (the block shape and the merge), FR-006 (the suite registry sharing the evidence-kind vocabulary), [FR-004](./FR-004-traceability-declaration.md) (the `constraint` trace target AC-20's obligation source targets), quire-rs FR-050-AC-47 (computed CoverageMatrix, `agent-ix/quire-rs#494`, reconciles obligations as well as trace targets)
- **Downstream**: agent-ix/quoin#89 (the test-plan advisor reads the merged catalog and matches its applicability rules), agent-ix/quoin#80 (method conformance is checked against it), agent-ix/quoin#91 (evidence adapters map tool output onto these kinds)
