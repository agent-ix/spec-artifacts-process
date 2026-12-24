# spec-artifacts-process

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)

> Filament Module: process artifact templates (ADR, Plan, Task, Review, Finding, TestMatrix, Standard) — Jinja .md.j2 templates

Agent-IX Filament module loaded by [`quire-cli`](https://github.com/agent-ix/quire-cli) and [`quoin`](https://github.com/agent-ix/quoin).

## Installing quire-cli

`@agent-ix` packages are published to public npm. Install the CLI globally:

```bash
npm install -g @agent-ix/quire-cli
```

See https://github.com/agent-ix/quire-cli#install for details.

## Install this module via npm

This module is also published as a config-only npm package: `@agent-ix/spec-artifacts-process`.
The package root **is** the Filament module (`manifest.yaml` + schemas/skeletons),
so it works directly as a `--module` target or via quoin's `package:` source.

```bash
npm install @agent-ix/spec-artifacts-process
```

```bash
# quoin — resolve the module from npm by name
quoin plugin install package:@agent-ix/spec-artifacts-process

# or point any tool at the installed package root
quire validate spec/**/*.md --module node_modules/@agent-ix/spec-artifacts-process
```

## Artifact types provided

| Kind | ID pattern | Description |
|------|------------|-------------|
| ADR | `ADR-{next:03d}` | Architecture Decision Record capturing a decision, its context and consequences; moves through `proposed → accepted → superseded → rejected` states and links via `supersedes`/`superseded_by`/`relates_to`/`depends_on`. |
| Plan | `Plan-{next:03d}` | An implementation plan that owns a set of member Tasks (expected artifact `Task`); links via `contains`/`depends_on`/`references`. |
| Task | `Task-{next:03d}` | A single unit of implementation work; links via `depends_on`/`verifies`/`references`. |
| Review | `Review-{next:03d}` | A review document that owns a set of member Findings (expected artifact `Finding`); top-level nav item, links via `reviews`/`references`. |
| Finding | `Finding-{next:03d}` | An individual review finding/issue; links via `found_in`/`blocks`/`references`. |
| TestMatrix | `TestMatrix-{next:03d}` | A requirement-to-test coverage matrix; links via `covers`/`references`. |
| Standard | `Standard-{next:03d}` | A normative standard definition with a stable `code` slug, description and application guidance; links via `references`. |

All artifacts share the `process-artifacts` grammar and require `id`, `title`, and `type` frontmatter; Standard additionally requires `code`.

### Object type: `standard`

The module also exposes a `standard` object type. It extracts a stable `code` slug (required), optional `name`/`link` frontmatter, a `description` from the **Description** section body, and a `guide` from the **Application Guidance** section body. These objects are referenced from spec frontmatter `standards_alignment[]`.

## How this module is used

### With quoin (recommended)

```bash
quoin plugin install path:../spec-artifacts-process
quoin catalog list
quoin catalog show ADR
quoin write . --types ADR,Plan
quoin review
```

See https://github.com/agent-ix/quoin.

### With quire-cli directly

```bash
quire schema ADR --module ./spec_artifacts_process
quire validate spec/**/*.md --module ./spec_artifacts_process
quire extract <DOC> --module ./spec_artifacts_process --archetype ADR
```

See https://github.com/agent-ix/quire-cli#usage-instructions.

### Formalization links

Use `// formalizes: FR-001-AC-1` above the corresponding QSL declaration.
For a Lean theorem, use the `ix-trace-lean` attribute and give Quire the binding
manifest exported by Lean.

## Trace tags in tests

A trace tag names the criteria a test verifies. Quire reads these forms under
this module:

| Language | Tag above or on the test |
|---|---|
| Rust | `#[trace("FR-007-AC-1")]` |
| Python | `@pytest.mark.trace("FR-007-AC-1")` |
| TypeScript | `trace("FR-007-AC-1")` |
| Shell | `# trace: FR-007-AC-1` |
| C and C++ | `// trace: FR-007-AC-1` |
| Ada and SPARK | `-- trace: FR-007-AC-1` |

In C and C++, put the tag in its own comment directly above the test. `//` and
`/* */` both work, and one tag can list several ids:

```c
#include "unity.h"

// trace: FR-007-AC-1, FR-007-AC-2
void test_lamp_lights(void) { TEST_ASSERT_TRUE(lamp_lit()); }

int main(void) {
    UNITY_BEGIN();
    RUN_TEST(test_lamp_lights);
    return UNITY_END();
}
```

```cpp
#include <gtest/gtest.h>

/* trace: FR-007-AC-3 */
TEST(Lamp, StaysDark) { EXPECT_FALSE(lamp_lit()); }
```

The comment holds the tag and nothing else. A tag line inside a `/* */` comment
that holds other text, such as a Doxygen block, is not counted. `quire matrix` warns
about it. A Doxygen block and the tag can sit next to each other as two
comments. The ids of one tag are all bare or all quoted.

Each `//` line is a comment of its own. A `//` line that is exactly a tag counts,
even in the middle of a sentence that runs over several lines.

C and C++ tags need quire-cli 0.59.0 or later, or a Quoin release whose notes say
that it reads C and C++. Under this module an older version stops
`quire coverage`, `quire matrix`, `quire trace` and `quoin matrix` with an error,
also in a project without C or C++ files.

Quire counts a tag only on a test it recognizes:

- Unity (C): `main` in the same file calls `RUN_TEST(name)` directly, between
  `UNITY_BEGIN()` and `UNITY_END()`. The file includes `unity.h` itself.
- GoogleTest (C++): the file includes `gtest/gtest.h` itself. An include through
  another header, such as `gmock/gmock.h`, does not count.
- CppUTest (C++): the file includes `CppUTest/TestHarness.h` itself.
- A C++ test inside an `#if` or `#ifdef` does not count.
- A `.h` file is read as C.

In Ada and SPARK (`.ads`, `.adb`), put the tag in a `--` comment of its own in
the comment block directly above the test:

```ada
--  trace: FR-007-AC-1
procedure Test_Lamp_Lights (T : in out Test) is
begin
   null;
end Test_Lamp_Lights;
```

The tag counts above a procedure body: one named `Test`, `Run_Test` or
`Test_...`, or one that the same file registers with AUnit. Ada tags and marks
need a Quire or Quoin whose notes say that it reads Ada. Under this module an
older version stops with an error, also in a project without Ada files.

## Marks on code

A mark names the requirement or the criteria that a piece of production code
implements. It is not evidence: only a test counts for a criterion.

| Language | Mark above or on the code |
|---|---|
| Rust | `#[implements("FR-007-AC-1")]` |
| Python | `@implements("FR-007-AC-1")` |
| TypeScript | `@implementing("FR-007-AC-1")` on a class or method, `implementing("FR-007-AC-1")(fn)` on a function |
| C and C++ | `// implements: FR-007-AC-1` |
| Ada and SPARK | `-- implements: FR-007-AC-1` |

In C and C++, put the mark in its own comment directly above the definition of
the function, method, class, struct, union, enum or namespace:

```c
// implements: FR-007-AC-1, FR-007-AC-2
int lamp_on(void) { return switch_relay(1); }
```

```cpp
class Lamp {
 public:
  // implements: FR-007-AC-3
  void dim() { level_ = 1; }
  void off();

 private:
  int level_ = 0;
};

/* implements: FR-007-AC-4 */
void Lamp::off() { level_ = 0; }
```

The rules for the comment are those of the C and C++ test tag above, so a `//`
line that is exactly a mark counts, also between lines of prose. The keyword is
lowercase. An id in any other comment does not count.

A mark also does not count in these places:

- Above a declaration without a body, such as a prototype in a header.
- Above a definition without a name: a C++ unnamed namespace, or a `typedef`
  that declares only a pointer or an array of an unnamed struct, union or enum,
  such as `typedef struct { int on; } *lamp_ref;`.
- Above `typedef struct { int on; } lamp_t;` (also `union` and `enum`), with a
  Quire built on a quire-rs that does not yet name such a type after its
  `typedef`, such as the published quire-cli 0.59.0. A later engine takes the
  mark and names `lamp_t`.
- On C++ code in a `.h` file, with quire-cli 0.59.0. It reads a `.h` file as C.

Quire gives no warning about such a mark. `quire trace --id FR-007-AC-1` lists the
code that counts.

An Ada mark, `-- implements: FR-007-AC-1`, goes in the comment block directly
above a package or subprogram.

The C and C++ marks are in `spec-artifacts-process` 0.46.0 and later. They need
the same Quire and Quoin versions as the C and C++ test tags.

## Contract assets

- `spec_artifacts_process/semantic/main.tsp` is the only definition of the
  semantic data models. It builds on `@agent-ix/semantic-core` and is its own
  npm project (`package.json`, committed `package-lock.json`,
  `tspconfig.yaml`, `scripts/`).
- `spec_artifacts_process/schemas/<Model>.json` are the JSON Schemas the
  official `@typespec/json-schema` emitter writes from it (`make schemas`).
  Never edit them by hand; `make schemas-check` fails when they drift. The
  `*-frontmatter.schema.json` files beside them are written by hand.
- `spec_artifacts_process/manifest.yaml` is written by hand: the archetypes and
  their extraction locators, the traceability declaration, the verification
  catalog and the `semantic` block.
- `spec_artifacts_process/skeletons/` holds one authoring skeleton per
  archetype, plus `Standard.sysml.md`.
- `spec_artifacts_process/mappings.yaml` (with `mappings.schema.json`) and
  `examples/` are repository data: they are not in the npm package, and
  nothing in this repository builds a record from Markdown.

## Development

The tooling is the official TypeSpec compiler for the models and Rust for the
tests. Run `make modules` for the pinned Quire CLI and upstream modules, and
`make install` for schema generation and the semantic-core schemas used by the
TestMatrix record test. There is no Python.

```bash
make install        # npm ci in spec_artifacts_process/semantic: TypeSpec compiler, emitter, semantic-core
make schemas        # emit spec_artifacts_process/schemas/ from semantic/main.tsp
make schemas-check  # fail when the committed schemas differ from the source
make modules        # upstream modules into tools/; cargo builds the pinned Quire CLI there
make test           # cargo test: strict Quire validation of tests/fixtures
make lint           # schemas-check, cargo fmt --check, clippy
make pack           # npm pack --dry-run
```

`cargo test` runs the suites over `tests/fixtures/`. `corpus` validates the
multi-repository corpus in `valid/` (its members are named in
`tests/fixtures/repos.txt`, so `ix://` links resolve between them) with
`quire validate --okf --strict` and expects no findings; each case in
`invalid/<case>/` replaces or adds a few of those files and must raise every
diagnostic its `expected-diagnostic.txt` names. `documents` validates single
documents with `quire validate --strict`, for the archetype contracts a
document meets on its own: `documents/valid/` must pass and each
`documents/invalid/<case>/` must raise its diagnostics. `skeletons` checks that
the corpus holds every shipped skeleton unchanged and that
`Standard.sysml.md` validates in place of its table form. `records` checks
what `quire extract --semantic`, `quire coverage`, `quire matrix` and
`quire relations` read. `catalog_advice` checks which verification method IDs
Quire recognizes. The published modules the corpus loads beside this one
(`spec-artifacts-iso`, `spec-objects-architecture`, `spec-objects-safety`,
`spec-objects-security`) are pinned in `tools/package.json`. The Quire CLI is
pinned in the `Makefile` as a quire-cli commit, and `make modules` builds it
with Cargo into `tools/quire-cli/`.
The Cargo package is test-only: it is never published and is not in the npm
package.

### Opt-in Quoin catalog checks

Run from the Process checkout after `make modules`. Set `QUOIN_REPO` to the
Quoin checkout used to build the compatible native binary at `QUOIN`, and set
`BASELINE_REV` to the Process revision before the catalog additions. The tests
copy the retained Quoin catalog fixture into private homes and compare the
source and packed module. Keep `QUIRE` unset to use the pinned CLI.

```bash
scratch=$(mktemp -d)
mkdir -p "$scratch/baseline" "$scratch/pack" "$scratch/packaged" "$scratch/quoin"
git archive "$BASELINE_REV" spec_artifacts_process | tar -x -C "$scratch/baseline"
git -C "$QUOIN_REPO" archive HEAD rust/crates/quoin-cli/tests/fixtures/retained-catalog/ix-home | tar -x -C "$scratch/quoin"
npm pack --pack-destination "$scratch/pack"
tar -xzf "$scratch"/pack/*.tgz -C "$scratch/packaged"

QUOIN="$QUOIN" \
QUOIN_CATALOG_HOME="$scratch/quoin/rust/crates/quoin-cli/tests/fixtures/retained-catalog/ix-home" \
PROCESS_BASELINE_MODULE="$scratch/baseline/spec_artifacts_process" \
PROCESS_PACKAGED_MODULE="$scratch/packaged/package" \
make test-catalog-advice CARGO='ix-build run --class block -- cargo'
```

To add a rule, add the document to `valid/` if it needs one, then one
`invalid/<case>/` holding only the changed file and the diagnostic it must
raise; a rule about one document alone goes under `documents/`. CI
(`.github/workflows/ci.yml`) runs the same targets and is dispatched manually.

To sweep every `spec/tests.md` of a corpus against the TestMatrix contract,
run `quire validate --strict --summary --module spec_artifacts_process --scope
<root> '*/spec/tests.md'` (it replaces the removed `scripts/testmatrix_sweep.py`; the
per-column value histogram that script printed has no Quire equivalent).
