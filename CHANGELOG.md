# Changelog

Changes to the `spec-artifacts-process` module that its users notice. The notes of
version 0.45.0 and earlier are on the
[releases page](https://github.com/agent-ix/spec-artifacts-process/releases).

## 0.46.0 (not released)

This version needs a quire-cli, or a Quoin release, that reads `syntax: c_macro`
marks; quire-cli 0.59.0 does not. An older version stops with an error under it. It also
needs a Quire that reads Ada, C#, Java and Go, which no published version does yet, and
one that reads `evidence_kinds`, which stops with an error without it.

### Fixed

- **An `NFR` without `Acceptance Criteria`:** an `NFR` whose only table is
  `Measurement and Evaluation` is no longer reported as not read (FR-004-AC-67).

### Added

- **Evidence kinds:** `evidence_kinds` lists seven kinds of evidence that a clause can ask
  for, with the facts each can show (FR-029). A type of any module says with `provides`
  where its records hold them, so a clause pack needs no change for a new type.

- **Trace tags and marks in Go:** `ixtrace.Verifies(t, "FR-007-AC-1")` in a test and
  `//ix:implements FR-007-AC-1` above a function, method or type (FR-004-AC-63 to
  AC-66). Go needs quire-cli 0.59.1 and Quoin 0.54.0 or later, neither released yet.

- **Trace tags and marks in Java:** `@Trace("FR-007-AC-1")` on a test method and
  `@Implements("FR-007-AC-1")` on a type, constructor or method (FR-004-AC-59 to
  AC-62).

- **Trace tags and marks in C#:** `[Trace("FR-007-AC-1")]` on a test method and
  `[Implements("FR-007-AC-1")]` on a type, method or property (FR-004-AC-55 to AC-58).

- **Trace tags in JavaScript:** the TypeScript forms also read `.js`, `.mjs`, `.cjs`,
  `.jsx`, `.mts` and `.cts` files, with a Quire that reads them (FR-004-AC-54).

- **Trace tags and marks in Ada and SPARK:** `-- trace: FR-007-AC-1` directly above a
  test and `-- implements: FR-007-AC-1` directly above a package or subprogram
  (FR-004-AC-52, FR-004-AC-53).

- **Control period:** `document_kind` may be `control-period`, a page on one period of a
  control: what was collected, its gaps, the sample, the deficiencies and their corrective
  actions.

- **Transformation report:** `document_kind` may be `transformation-report`, a report to a
  board or sponsor on a transformation: findings, options, decision, roadmap, benefits and
  risks.

- **Two `DossierDocument` kinds:** `document_kind` may be `cybersecurity-risk-assessment` or
  `exposure-report`. An export of a package that holds either document no longer stops at
  frontmatter validation.

- **Second producer name:** `producer_identity.name` of a `DossierDocument` may be `dossier`
  as well as `quoin`. Documents that name `quoin` still validate.

- **Marks on C and C++ code:** `IX_IMPLEMENTS("FR-007-AC-1");` directly above a
  function, method, class, struct, union, enum or namespace names it as code of
  that requirement (FR-004-AC-47 to FR-004-AC-51). The same id in a comment does
  not count, and neither does a mark above a definition without a name.
- **Trace marks in C and C++ tests:** `IX_TRACE("FR-007-AC-1", "TC-1");` directly
  above a Unity, GoogleTest or CppUTest test (FR-004-AC-44 to FR-004-AC-46).

No released version of this module reads C or C++ comment forms.

See [Marks on code](README.md#marks-on-code) and
[Trace tags in tests](README.md#trace-tags-in-tests).
