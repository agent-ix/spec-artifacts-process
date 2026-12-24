# Changelog

Changes to the `spec-artifacts-process` module that its users notice. The notes of
version 0.45.0 and earlier are on the
[releases page](https://github.com/agent-ix/spec-artifacts-process/releases).

## 0.46.0 (not released)

This version needs quire-cli 0.59.0 or later, or a Quoin release whose notes say
that it reads C and C++. An older version stops with an error under it. It also
needs a Quire that reads Ada, which no published version does yet.

### Added

- **Trace tags and marks in Ada and SPARK:** `-- trace: FR-007-AC-1` directly above a
  test and `-- implements: FR-007-AC-1` directly above a package or subprogram
  (FR-004-AC-52, FR-004-AC-53).

- **Two `DossierDocument` kinds:** `document_kind` may be `cybersecurity-risk-assessment` or
  `exposure-report`. An export of a package that holds either document no longer stops at
  frontmatter validation.

- **Second producer name:** `producer_identity.name` of a `DossierDocument` may be `dossier`
  as well as `quoin`. Documents that name `quoin` still validate.

- **Marks on C and C++ code:** `// implements: FR-007-AC-1` directly above a
  function, method, class, struct, union, enum or namespace names it as code of
  that requirement (FR-004-AC-47 to FR-004-AC-51). 0.46.0 is the first version that
  has this form. The same id in an ordinary comment does not count, and neither does
  a mark above a definition without a name. A struct, union or enum without a name
  takes the name of its `typedef` (`typedef struct { int on; } lamp_t;`) with a
  Quire built on quire-rs commit ccc3ee9 or later; the published quire-cli 0.59.0 does not
  name it.
- **Trace tags in C and C++ tests:** `// trace: FR-007-AC-1` directly above a Unity,
  GoogleTest or CppUTest test (FR-004-AC-44 to FR-004-AC-46).

See [Marks on code](README.md#marks-on-code) and
[Trace tags in tests](README.md#trace-tags-in-tests).
