//! What Quire reads from documents and sources under this module:
//! `quire extract --semantic`, `quire coverage`, `quire matrix` and
//! `quire relations`.
//!
//! - A Standard with both Properties forms, a clause heading that is not an
//!   Identifier, or a fence outside any clause heading is refused by the
//!   semantic extraction with its code.
//! - Coverage carries the document's criticality onto each criterion
//!   obligation, and never a default.
//! - The ADRs of the design corpus realize their FR and NFR.
//! - A role spec outside `spec/` mints nothing.
//! - The traceability declaration credits implementation markers only in the
//!   forms it declares, and a Status-free matrix still binds a tagged test.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use support::{copy_tree, fixtures, members, module_args, quire, root, scratch};

fn own() -> PathBuf {
    root().join("spec_artifacts_process")
}

fn iso() -> PathBuf {
    root().join("tools/node_modules/@agent-ix/spec-artifacts-iso")
}

fn run(args: &[&str], modules: &[PathBuf], extra: &[String]) -> Output {
    let mut command = Command::new(quire());
    command.args(args);
    for module in modules {
        command.arg("--module").arg(module);
    }
    command
        .args(extra)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()))
}

fn json(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("quire prints JSON")
}

/// `quire coverage --json` over `scope` with this module (and iso when asked).
fn coverage(scope: &Path, with_iso: bool) -> Value {
    let mut modules = Vec::new();
    if with_iso {
        modules.push(iso());
    }
    modules.push(own());
    json(&run(
        &["coverage", "--json"],
        &modules,
        &["--scope".into(), scope.display().to_string()],
    ))
}

fn write(dir: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let target = dir.join(path);
        fs::create_dir_all(target.parent().expect("parent")).expect("dir");
        fs::write(target, text).expect("write");
    }
}

/// Implements: FR-010-AC-4.
#[test]
fn each_standard_defect_refuses_the_semantic_extraction_with_its_code() {
    const STANDARD: &str = "example/spec/standards/Standard-001.md";
    let mut failures = Vec::new();
    for (fixture, code) in [
        ("both-forms", "semantic.properties-both-forms"),
        (
            "clause-id-not-identifier",
            "semantic.clause-id-not-identifier",
        ),
        ("clause-without-fence", "semantic.clause-without-id"),
    ] {
        let corpus = scratch(&format!("standard-{fixture}"));
        copy_tree(&fixtures().join("valid"), &corpus);
        fs::copy(
            fixtures().join(format!("standard/{fixture}.md")),
            corpus.join(STANDARD),
        )
        .expect("swap in the standard");
        let mut repos = Vec::new();
        for (repo, dir) in members() {
            repos.push("--repo".to_string());
            repos.push(format!("{repo}={}", corpus.join(dir).display()));
        }
        let mut command = Command::new(quire());
        command
            .args(["--diagnostics-format", "json", "extract"])
            .arg(corpus.join(STANDARD))
            .arg("--semantic")
            .args(module_args())
            .args(&repos);
        let output = command.output().expect("run quire extract");
        let stderr = String::from_utf8_lossy(&output.stderr);
        if output.status.success() || !stderr.contains(&format!("\"kind\":\"{code}\"")) {
            failures.push(format!("{fixture}: expected {code}\n{stderr}"));
        }
        let _ = fs::remove_dir_all(&corpus);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Implements: FR-007-AC-17 (TC-226).
#[test]
fn coverage_obligations_carry_the_document_rating_and_never_default() {
    let report = coverage(&fixtures().join("valid/criticality"), true);
    let rated = |id: &str| {
        report["obligations"]
            .as_array()
            .expect("obligations")
            .iter()
            .find(|o| o["id"] == id)
            .unwrap_or_else(|| panic!("no obligation {id}"))
            .get("criticality")
            .cloned()
    };
    assert_eq!(rated("FR-001-AC-1"), Some(Value::from("high")));
    assert_eq!(rated("NFR-001-AC-1"), Some(Value::from("low")));
    assert!(rated("FR-002-AC-1").is_none_or(|v| v.is_null()));
}

/// Implements: FR-017-AC-9 (TC-225).
#[test]
fn relations_report_the_adrs_as_realizing_the_fr_and_the_nfr() {
    let member = fixtures().join("valid/design-fixture");
    // Without spec-objects-security, three architecture relations that need
    // its data-classification types are dropped and the run exits 1; the
    // report is still printed, and these two relations do not depend on them.
    let output = run(
        &["relations", "--json"],
        // The relations report resolves no transitive module dependency, so
        // only the modules that declare the relation and its verb load.
        &[
            iso(),
            root().join("tools/node_modules/@agent-ix/spec-objects-architecture"),
            own(),
        ],
        &[
            "--repo".into(),
            format!("agent-ix/design-fixture={}", member.display()),
        ],
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!("{e}: {}", String::from_utf8_lossy(&output.stderr));
    });
    for (relation, requirement, adr) in [
        ("fr-has-design-element", "FR-001", "ADR-001"),
        ("nfr-has-design-element", "NFR-001", "ADR-002"),
    ] {
        let row = report["relations"]
            .as_array()
            .expect("relations")
            .iter()
            .filter(|rel| rel["name"] == relation)
            .flat_map(|rel| rel["rows"].as_array().expect("rows").iter())
            .find(|row| row["document"]["id"] == requirement)
            .unwrap_or_else(|| panic!("{relation}: no row for {requirement}"));
        assert_eq!(row["state"], "covered", "{relation} {requirement}");
        let linked: Vec<(&str, &str)> = row["linked"]
            .as_array()
            .expect("linked")
            .iter()
            .map(|e| (e["id"].as_str().unwrap(), e["archetype"].as_str().unwrap()))
            .collect();
        assert!(
            linked.contains(&(adr, "ADR")),
            "{relation} {requirement}: {linked:?}"
        );
    }
}

/// Implements: FR-021-AC-8.
#[test]
fn a_role_spec_outside_spec_mints_nothing() {
    let dir = scratch("roles-outside-spec");
    copy_tree(
        &fixtures().join("valid/roles/spec/roles"),
        &dir.join("roles"),
    );
    write(
        &dir,
        &[(
            "spec/index.md",
            "---\ntype: index\ntitle: \"Index\"\n---\n# Index\n\n## Contents\n\n* none\n",
        )],
    );
    let report = coverage(&dir, false);
    let _ = fs::remove_dir_all(&dir);
    assert!(
        report
            .get("minted_targets")
            .and_then(Value::as_array)
            .is_none_or(Vec::is_empty),
        "{report}"
    );
    assert_eq!(report["totals"]["total"], 0);
}

const SPEC: &str = "---\nid: FR-001\ntype: FR\ntitle: Cases\n---\n\n## Acceptance Criteria\n\n\
| ID | Criteria | Verification |\n| --- | --- | --- |\n\
| FR-001-AC-1 | First case. | Unit |\n| FR-001-AC-2 | Second case. | Unit |\n\
| FR-001-AC-3 | Third case. | Unit |\n| FR-001-AC-4 | Fourth case. | Unit |\n";

/// `(path, symbol, trace id, form)` of every implementation edge Quire credits
/// for `files` beside a one-FR spec.
fn implements(
    name: &str,
    files: &[(&str, &str)],
) -> (Vec<(String, String, String, String)>, Value) {
    let dir = scratch(name);
    write(&dir, &[("spec/FR-001.md", SPEC)]);
    write(&dir, files);
    let report = coverage(&dir, false);
    let _ = fs::remove_dir_all(&dir);
    let mut edges: Vec<(String, String, String, String)> = report
        .get("implements")
        .and_then(Value::as_array)
        .map(|edges| {
            edges
                .iter()
                .map(|e| {
                    let s = |k: &str| e[k].as_str().unwrap_or_default().to_string();
                    (s("path"), s("symbol"), s("trace_id"), s("form"))
                })
                .collect()
        })
        .unwrap_or_default();
    edges.sort();
    (edges, report)
}

fn edge(path: &str, symbol: &str, id: &str, form: &str) -> (String, String, String, String) {
    (path.into(), symbol.into(), id.into(), form.into())
}

/// Implements: FR-004-AC-28 (TC-157).
#[test]
fn rust_implements_attribute_and_line_credit_production_scope() {
    let (edges, report) = implements(
        "rust-implements",
        &[(
            "src/lib.rs",
            "use ix_trace_rs::implements;\n\n\
             #[implements(\"FR-001-AC-1\", \"FR-001-AC-2\")]\n\
             pub fn handle_input(value: &str) -> usize { value.len() }\n\n\
             /// Implements: FR-001-AC-1\n\
             pub fn comment_only(value: &str) -> usize { value.len() }\n",
        )],
    );
    let mut want = vec![
        edge(
            "src/lib.rs",
            "handle_input",
            "FR-001-AC-1",
            "rust-implements-attribute",
        ),
        edge(
            "src/lib.rs",
            "handle_input",
            "FR-001-AC-2",
            "rust-implements-attribute",
        ),
        edge(
            "src/lib.rs",
            "comment_only",
            "FR-001-AC-1",
            "rust-implements-line",
        ),
    ];
    want.sort();
    assert_eq!(edges, want);
    assert_eq!(report["totals"]["backed"], 0);
}

fn ids(edges: &[(String, String, String, String)]) -> Vec<&str> {
    let mut ids: Vec<&str> = edges.iter().map(|e| e.2.as_str()).collect();
    ids.sort();
    ids.dedup();
    ids
}

/// Implements: FR-004-AC-27 (TC-156).
#[test]
fn attributes_inside_rust_comments_and_strings_credit_nothing() {
    let (edges, _) = implements(
        "rust-text",
        &[(
            "src/lib.rs",
            "pub fn block_comment_example() {\n/*\n#[implements(\"FR-001-AC-1\")]\n*/\n}\n\
             pub fn raw_string_example() {\nlet _example = r#\"\n#[implements(\"FR-001-AC-2\")]\n\"#;\n}\n\
             #[implements(\"FR-001-AC-3\")]\npub fn real_attribute() {}\n",
        )],
    );
    assert_eq!(ids(&edges), ["FR-001-AC-3"]);
}

/// Implements: FR-004-AC-29 (TC-158).
#[test]
fn trailing_rust_attribute_forms_still_credit() {
    let (edges, _) = implements(
        "rust-trailing",
        &[(
            "src/lib.rs",
            "#[implements(\"FR-001-AC-1\")] // why\npub fn trailing_comment() {}\n\
             #[implements(\"FR-001-AC-2\")] pub fn same_line() {}\n\
             #[implements(\"FR-001-AC-3\" ,)]\npub fn spaced_comma() {}\n\
             #[implements(\"FR-001-AC-4\"\n,)]\npub fn newline_comma() {}\n",
        )],
    );
    assert_eq!(
        ids(&edges),
        ["FR-001-AC-1", "FR-001-AC-2", "FR-001-AC-3", "FR-001-AC-4"]
    );
}

const PY_PRODUCTION: &str = "from ix_trace_py import implements\nimport ix_trace_py\nimport ix_trace_py as t\n\n\
@implements(\"FR-001-AC-1\")\ndef plain():\n    pass\n\n\
@ix_trace_py.implements(\"FR-001-AC-2\")\ndef qualified():\n    pass\n\n\
@t.implements(\"FR-001-AC-1\")\ndef renamed():\n    pass\n";

const TS_PRODUCTION: &str = "import * as ixTrace from \"@agent-ix/ix-trace-ts\";\n\
import { implementing } from \"@agent-ix/ix-trace-ts\";\nimport * as t from \"@agent-ix/ix-trace-ts\";\n\n\
@implementing(\"FR-001-AC-1\")\nexport class Decorated {\n  @ixTrace.implementing(\"FR-001-AC-2\")\n  method(): void {}\n}\n\n\
export const wrapped = implementing(\"FR-001-AC-1\")(() => 1);\n\
export const qualified = ixTrace.implementing(\"FR-001-AC-2\")(() => 2);\n\
export const renamed = t.implementing(\"FR-001-AC-1\")(() => 3);\n";

/// Implements: FR-004-AC-33 (TC-162).
#[test]
fn structural_python_and_typescript_implements_credit_production_scope() {
    let (edges, report) = implements(
        "structural",
        &[("src/mod.py", PY_PRODUCTION), ("src/mod.ts", TS_PRODUCTION)],
    );
    let mut want = vec![
        edge(
            "src/mod.py",
            "plain",
            "FR-001-AC-1",
            "python-implements-decorator",
        ),
        edge(
            "src/mod.py",
            "qualified",
            "FR-001-AC-2",
            "python-implements-decorator",
        ),
        edge(
            "src/mod.ts",
            "Decorated",
            "FR-001-AC-1",
            "typescript-implements-decorator",
        ),
        edge(
            "src/mod.ts",
            "Decorated.method",
            "FR-001-AC-2",
            "typescript-implements-decorator",
        ),
        edge(
            "src/mod.ts",
            "wrapped",
            "FR-001-AC-1",
            "typescript-implements-wrapper",
        ),
        edge(
            "src/mod.ts",
            "qualified",
            "FR-001-AC-2",
            "typescript-implements-wrapper",
        ),
    ];
    want.sort();
    assert_eq!(edges, want);
    assert_eq!(report["totals"]["backed"], 0);
}

/// Implements: FR-004-AC-34 (TC-163).
#[test]
fn python_and_typescript_implements_comments_bind_nothing() {
    let (edges, _) = implements(
        "comments",
        &[
            ("src/mod.py", "# Implements: FR-001\ndef f():\n    pass\n"),
            (
                "src/mod.ts",
                "// Implements: FR-001\nexport function f(): void {}\n",
            ),
        ],
    );
    assert!(edges.is_empty(), "{edges:?}");
}

/// Implements: FR-004-AC-35 (TC-164).
#[test]
fn misplaced_structural_markers_bind_nothing() {
    let (edges, report) = implements(
        "misplaced",
        &[
            (
                "tests/test_mod.py",
                "from ix_trace_py import implements\n\n@implements(\"FR-001-AC-1\")\ndef test_x():\n    pass\n",
            ),
            (
                "src/mod.py",
                "import pytest\n\n@pytest.mark.trace(\"FR-001-AC-1\")\ndef production():\n    pass\n",
            ),
            (
                "tests/mod.test.ts",
                "import { implementing } from \"@agent-ix/ix-trace-ts\";\nit(\"x\", implementing(\"FR-001-AC-1\")(() => {}));\n",
            ),
            (
                "src/ctl.py",
                "from ix_trace_py import implements\n\n@implements(\"FR-001-AC-2\")\ndef ctl():\n    pass\n",
            ),
            (
                "src/ctl.ts",
                "import { implementing } from \"@agent-ix/ix-trace-ts\";\nexport const ctl = implementing(\"FR-001-AC-2\")(() => 1);\n",
            ),
            (
                "src/mod.ts",
                "import { trace } from \"@agent-ix/ix-trace-ts\";\nexport const production = trace(\"FR-001-AC-1\")(() => 1);\n",
            ),
        ],
    );
    let mut want = vec![
        edge(
            "src/ctl.py",
            "ctl",
            "FR-001-AC-2",
            "python-implements-decorator",
        ),
        edge(
            "src/ctl.ts",
            "ctl",
            "FR-001-AC-2",
            "typescript-implements-wrapper",
        ),
    ];
    want.sort();
    assert_eq!(edges, want);
    assert_eq!(report["totals"]["backed"], 0);
}

/// Implements: FR-003-AC-17, FR-013-AC-9 (TC-196).
#[test]
fn a_status_free_matrix_still_binds_a_tagged_test() {
    let dir = scratch("status-free");
    write(
        &dir,
        &[
            (
                "spec/FR-001-example.md",
                "---\nid: FR-001\ntitle: Example\ntype: FR\n---\n# FR-001: Example\n\n## Acceptance Criteria\n\n\
                 | ID | Criteria | Verification |\n|----|----------|--------------|\n\
                 | FR-001-AC-1 | Example criterion | Test |\n",
            ),
            (
                "spec/tests.md",
                "---\nid: TM-001\ntitle: Example matrix\ntype: TestMatrix\n---\n# TM-001: Example matrix\n\n\
                 ## Test Case Summary\n\n| Test ID | Title | Type | Priority | Traces To |\n\
                 |---------|-------|------|----------|-----------|\n| TC-001 | Example test | Unit | P1 | FR-001-AC-1 |\n",
            ),
            (
                "tests/test_example.py",
                "import pytest\n\n@pytest.mark.trace(\"TC-001\", \"FR-001-AC-1\")\ndef test_example():\n    pass\n",
            ),
        ],
    );
    let report = json(&run(
        &["matrix", "--format", "json"],
        &[iso(), own()],
        &["--scope".into(), dir.display().to_string()],
    ));
    let _ = fs::remove_dir_all(&dir);
    let mut found = Vec::new();
    collect(&report["coverage_matrix"], "FR-001-AC-1", &mut found);
    assert_eq!(found.len(), 1, "the criterion appears once");
    assert_eq!(found[0]["status"], "tagged");
    assert!(
        found[0]["binders"]
            .as_array()
            .expect("binders")
            .iter()
            .any(|b| b["qualified_name"] == "test_example")
    );
}

fn collect<'a>(value: &'a Value, id: &str, out: &mut Vec<&'a Value>) {
    match value {
        Value::Object(map) => {
            if map.get("id").and_then(Value::as_str) == Some(id) {
                out.push(value);
            }
            map.values().for_each(|child| collect(child, id, out));
        }
        Value::Array(items) => items.iter().for_each(|child| collect(child, id, out)),
        _ => {}
    }
}
