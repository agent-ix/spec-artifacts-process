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
| TypeScript and JavaScript | `trace("FR-007-AC-1")` |
| Shell | `# trace: FR-007-AC-1` |
| C and C++ | `IX_TRACE("FR-007-AC-1");` |
| Ada and SPARK | `-- trace: FR-007-AC-1` |
| C# | `[Trace("FR-007-AC-1")]` |
| Java | `@Trace("FR-007-AC-1")` |
| Go | `ixtrace.Verifies(t, "FR-007-AC-1")` |

In C and C++, put the mark directly above the test. It is code, ends with `;`
and can list several ids:

```c
#include "unity.h"

IX_TRACE("FR-007-AC-1", "FR-007-AC-2");
void test_lamp_lights(void) { TEST_ASSERT_TRUE(lamp_lit()); }

int main(void) {
    UNITY_BEGIN();
    RUN_TEST(test_lamp_lights);
    return UNITY_END();
}
```

```cpp
#include <gtest/gtest.h>

IX_TRACE("FR-007-AC-3", "TC-12");
TEST(Lamp, StaysDark) { EXPECT_FALSE(lamp_lit()); }
```

The module reads the marks and does not define the macros: your project's C or
C++ trace header does. A mark holds 1 to 16 plain string literals, one id in
each. An identifier, a prefixed or escaped literal, two literals side by side,
a trailing comma and a 17th id make the mark count for nothing. Text that is not
a mark is ordinary C or C++, and where that is invalid Quire reports the file as
not read. Several marks can stand above one test. A `// trace:` comment is not read. A mark directly above an `#ifdef`,
or at the end of a file, binds nothing and gets no message.

C and C++ marks need a Quire or Quoin release that reads `syntax: c_macro`;
quire-cli 0.59.0 does not. Under this module an older version stops
`quire coverage`, `quire matrix`, `quire trace` and `quoin matrix` with an error,
also in a project without C or C++ files.

Quire counts a tag only on a test it recognizes:

- Unity (C): `main` in the same file calls `RUN_TEST(name)` directly, between
  `UNITY_BEGIN()` and `UNITY_END()`. The file includes `unity.h` itself.
- GoogleTest (C++): the file includes `gtest/gtest.h` itself. An include through
  another header, such as `gmock/gmock.h`, does not count.
- CppUTest (C++): the file includes `CppUTest/TestHarness.h` itself.
- A C++ test inside an `#if` or `#ifdef` does not count.
- A GoogleTest `TEST` or `TEST_F` in a `.h` file binds its ids.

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

In C#, put the attribute on the test method, alone or in one list with the test
attribute. It can list several ids:

```csharp
[Fact, Trace("FR-007-AC-2", "TC-041")]
public void Parses_a_frame() { }
```

A test is a method with `Fact`, `Theory`, `Test`, `TestCase`, `TestCaseSource`,
`TestMethod` or `DataTestMethod`, bare, qualified or with the `Attribute` suffix,
generic forms such as `[TestCase<int>(1)]` included. A custom attribute name,
such as `SkippableFact`, is not read as a test. The module reads the attributes
and does not define them: your project's C# trace library does.

Each argument is a plain `"..."` literal holding one id. A constant, `nameof`, a
concatenation or a verbatim or raw string makes the attribute count for nothing,
and an id in a comment, XML documentation comment or string does not count.

An id inside `#if` counts, even where no build defines the symbol. A branch is
left out only where the file itself shows that no build compiles it: its
condition, or that of an earlier branch, is decided by `true`, `false` and the
names the file sets with `#define` and `#undef`. C# needs a Quire or Quoin whose notes say that it reads
C#. Under this module an older version stops with an error, also in a project
without C# files.

In Java, put the annotation on the test method. Several ids go in braces:

```java
@Test
@Trace({"FR-007-AC-2", "TC-041"})
void parsesAFrame() { }
```

A test is a method with `Test`, `ParameterizedTest`, `RepeatedTest`,
`TestFactory` or `TestTemplate`, bare or qualified. In a class annotated `Test`,
a `public`, non-static `void` method with no TestNG configuration annotation,
such as `BeforeMethod`, is a test too. A custom annotation that wraps one of these is not read.
The module reads the annotations and does not define them: your project's Java
trace library does.

Each argument is a plain `"..."` literal holding one id. A constant, a
concatenation, a text block or a named argument such as `value =` makes the
annotation count for nothing, and an id in a comment or string does not count.
Java needs a Quire or Quoin whose notes say that it reads Java. Under this module
an older version stops with an error, also in a project without Java files.

In Go, call `ixtrace.Verifies` in the body of the test function. It can list
several ids:

```go
func TestParsesAFrame(t *testing.T) {
	ixtrace.Verifies(t, "FR-007-AC-2", "TC-041")
}
```

A test is a `Test`, `Benchmark` or `Fuzz` function of a `_test.go` file, as the
`go` command decides it. The call is a statement of its own. A call inside a
`t.Run`, `f.Fuzz` or deferred closure counts for the test function around it.
The module reads the call and does not define it: your project's Go trace
library does, and the import must keep the name `ixtrace`.

The first argument is a plain identifier, and each id is a plain string literal.
A constant, a variable such as `tc.id`, a concatenation, `ids...` or a literal
with an escape makes the whole call count for nothing, and Quire warns. A
renamed import, a call in a helper function and an id in a comment or string do
not count. A table test writes its ids in the test body, not in the table.

Go needs quire-cli 0.59.1 or later (quire-rs `93d069f7`) and Quoin 0.54.0 or
later. Neither is released yet. Under this module an older version stops with an
error, also in a project without Go files.

## Marks on code

A mark names the requirement or the criteria that a piece of production code
implements. It is not evidence: only a test counts for a criterion.

| Language | Mark above or on the code |
|---|---|
| Rust | `#[implements("FR-007-AC-1")]` |
| Python | `@implements("FR-007-AC-1")` |
| TypeScript and JavaScript | `@implementing("FR-007-AC-1")` on a class or method, `implementing("FR-007-AC-1")(fn)` on a function |
| C and C++ | `IX_IMPLEMENTS("FR-007-AC-1");` |
| Ada and SPARK | `-- implements: FR-007-AC-1` |
| C# | `[Implements("FR-007-AC-1")]` |
| Java | `@Implements("FR-007-AC-1")` |
| Go | `//ix:implements FR-007-AC-1` |

In C and C++, put the mark directly above the definition of the function,
method, class, struct, union, enum or namespace:

```c
IX_IMPLEMENTS("FR-007-AC-1", "FR-007-AC-2");
int lamp_on(void) { return switch_relay(1); }
```

```cpp
class Lamp {
 public:
  IX_IMPLEMENTS("FR-007-AC-3");
  void dim() { level_ = 1; }
  void off();

 private:
  int level_ = 0;
};

IX_IMPLEMENTS("FR-007-AC-4");
void Lamp::off() { level_ = 0; }
```

The rules for the arguments are those of the C and C++ test mark above. Blank
lines and comments between the mark and the definition change nothing. An id in a
comment does not count, and a `// implements:` comment is not read.

A mark also does not count in these places:

- Above a `#pragma` or `#define` line that stands between it and the definition.
- Above a declaration without a body, such as a prototype in a header.
- Above a definition without a name: a C++ unnamed namespace, or a `typedef`
  that declares only a pointer or an array of an unnamed struct, union or enum,
  such as `typedef struct { int on; } *lamp_ref;`.

Quire gives no warning about such a mark. `quire trace --id FR-007-AC-1` lists the
code that counts.

An Ada mark, `-- implements: FR-007-AC-1`, goes in the comment block directly
above a package or subprogram.

The C and C++ marks are in `spec-artifacts-process` 0.46.0 and later. They need
the same Quire and Quoin versions as the C and C++ test marks.

In C#, put the attribute on the type, method, constructor or property that
implements the criterion. On a field, a constant, an event without accessors or
an enum member it binds nothing. A test method takes `Trace`, never
`Implements`:

```csharp
[Implements("FR-007-AC-1")]
public sealed class Parser
{
    [Implements("FR-007-AC-2", "FR-007-AC-3")]
    public Frame Parse(byte[] data) => Frame.From(data);
}
```

In Java, put the annotation on the class, interface, enum, record, constructor
or method that implements the criterion. On a field or a parameter it binds
nothing. A test method takes `Trace`, never `Implements`:

```java
@Implements("FR-007-AC-1")
public final class Parser {
    @Implements({"FR-007-AC-2", "FR-007-AC-3"})
    public Frame parse(byte[] data) { return Frame.from(data); }
}
```

In Go, put the directive in the comment block directly above the function,
method or type. Several ids are separated by commas:

```go
//ix:implements FR-007-AC-1, FR-007-AC-2
func (p *Parser) Parse(data []byte) Frame { return frameFrom(data) }
```

The directive is a `//` line of its own with no space after `//`. In a
`type ( ... )` group, put it above the type inside the group. In a `/* */`
comment, above a blank line, at the end of a code line, in a function body or
above a `var`, `const`, field or test it binds nothing. The Go mark needs the
same Quire and Quoin versions as the Go test tag.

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
make native-setup   # build the packer from filament-core-data at FCD_REV
make native-lower   # check native/declarations.json and its samples
make native         # build and verify Rust, TypeScript and Python packages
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
