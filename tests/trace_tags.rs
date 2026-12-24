//! The C, C++ and Ada forms for tests and for code of this module, read by Quire.
//!
//! The Quire CLI under test must have the C and C++ adapters (quire-rs 0.73.1),
//! name an unnamed `typedef struct` after its typedef (quire-rs #872), read
//! `syntax: c_macro` marks (quire-rs FR-051-AC-91 to AC-93) and have the Ada
//! adapter (quire-rs #873). The JavaScript test needs quire-rs FR-051-AC-94,
//! the C# tests its `csharp-symbols` feature and the Java tests its
//! `java-symbols` feature. The Go tests need its `go-symbols` feature.
//! `QUIRE` names it.

mod support;

use std::fs;
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::Value;
use support::{quire, root, scratch};

/// The `key: value` lines of the trace form `name` in the module manifest.
fn form(name: &str) -> Vec<String> {
    let manifest =
        fs::read_to_string(root().join("spec_artifacts_process/manifest.yaml")).expect("manifest");
    manifest
        .lines()
        .skip_while(|line| line.trim() != format!("- name: {name}"))
        .skip(1)
        .take_while(|line| line.starts_with("      "))
        .map(|line| line.trim().to_string())
        .collect()
}

fn value(lines: &[String], key: &str) -> String {
    lines
        .iter()
        .find_map(|line| line.strip_prefix(&format!("{key}: ")))
        .unwrap_or_else(|| panic!("no `{key}` in {lines:?}"))
        .trim_matches('\'')
        .to_string()
}

/// Run `quire` with this module over a one-FR tree holding `files`.
fn run(name: &str, args: &[&str], files: &[(&str, &str)]) -> Value {
    let dir = scratch(name);
    fs::create_dir_all(dir.join("spec")).expect("spec dir");
    let rows: String = (1..=30)
        .map(|n| format!("| FR-001-AC-{n} | Case {n}. | Test |\n"))
        .collect();
    fs::write(
        dir.join("spec/FR-001.md"),
        format!(
            "---\nid: FR-001\ntype: FR\ntitle: Cases\n---\n\n## Acceptance Criteria\n\n\
             | ID | Criteria | Verification |\n| --- | --- | --- |\n{rows}"
        ),
    )
    .expect("spec");
    for (path, text) in files {
        let target = dir.join(path);
        fs::create_dir_all(target.parent().expect("parent")).expect("dir");
        fs::write(target, text).expect("write");
    }
    let output = Command::new(quire())
        .args(args)
        .arg("--module")
        .arg(root().join("spec_artifacts_process"))
        .arg("--scope")
        .arg(&dir)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}", quire().display()));
    let _ = fs::remove_dir_all(&dir);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("quire prints JSON")
}

/// `symbol trace-id form` of every test claim on a criterion of FR-001, sorted.
fn claims(name: &str, files: &[(&str, &str)]) -> Vec<String> {
    relations("verifies", name, files)
}

/// `symbol trace-id form` of every `relation` to FR-001 or its criteria, sorted.
fn relations(relation: &str, name: &str, files: &[(&str, &str)]) -> Vec<String> {
    query(relation, name, &["--id", "FR-001", "--prefix"], files)
}

/// `symbol trace-id form` of every `relation` that `quire trace` returns for `selector`, sorted.
fn query(relation: &str, name: &str, selector: &[&str], files: &[(&str, &str)]) -> Vec<String> {
    let args = [&["trace", "--format", "json"], selector].concat();
    let report = run(name, &args, files);
    let mut claims: Vec<String> = report["claims"][relation]
        .as_array()
        .unwrap_or_else(|| panic!("no {relation} in {report}"))
        .iter()
        .map(|claim| {
            let text = |key: &str| claim[key].as_str().unwrap_or_default().to_string();
            format!("{} {} {}", text("symbol"), text("trace_id"), text("form"))
        })
        .collect();
    claims.sort();
    claims
}

fn expected(form: &str, rows: &[(&str, u32)]) -> Vec<String> {
    let mut claims: Vec<String> = rows
        .iter()
        .map(|(symbol, n)| format!("{symbol} FR-001-AC-{n} {form}"))
        .collect();
    claims.sort();
    claims
}

/// A Unity file registering every function of `tests` in `main`.
fn unity(tests: &[(&str, &str)]) -> String {
    let mut source = String::from("#include \"unity.h\"\n\n");
    for (_, definition) in tests {
        source.push_str(definition);
        source.push_str("\n\n");
    }
    source.push_str("int main(void) {\n    UNITY_BEGIN();\n");
    for (name, _) in tests {
        source.push_str(&format!("    RUN_TEST({name});\n"));
    }
    source.push_str("    return UNITY_END();\n}\n");
    source
}

/// The key lines of every entry of `trace_tags.markers`.
fn markers() -> Vec<Vec<String>> {
    let manifest =
        fs::read_to_string(root().join("spec_artifacts_process/manifest.yaml")).expect("manifest");
    let start = manifest.find("\n    markers:\n").expect("markers");
    let end = start
        + manifest[start..]
            .find("\n    implements:\n")
            .expect("implements");
    let mut entries: Vec<Vec<String>> = Vec::new();
    for line in manifest[start..end].lines().map(str::trim) {
        if line.starts_with("- name: ") {
            entries.push(vec![line[2..].to_string()]);
        } else if let Some(entry) = entries.last_mut()
            && !line.is_empty()
            && !line.starts_with('#')
        {
            entry.push(line.to_string());
        }
    }
    entries
}

#[trace("FR-004-AC-3")]
#[test]
fn each_language_has_exactly_one_templated_marker() {
    let entries = markers();
    let mut declared: Vec<(String, String)> = entries
        .iter()
        .map(|entry| (value(entry, "language"), value(entry, "template")))
        .collect();
    declared.sort();
    let wanted = [
        ("ada", "-- trace: {ids}"),
        ("c", "IX_TRACE({ids});"),
        ("cpp", "IX_TRACE({ids});"),
        ("csharp", "[Trace({ids})]"),
        ("go", "ixtrace.Verifies(t, {ids})"),
        ("java", "@Trace({ {ids} })"),
        ("python", "@pytest.mark.trace({ids})"),
        ("rust", "#[trace({ids})]"),
        ("shell", "# trace: {ids}"),
        ("typescript", "trace({ids})"),
    ]
    .map(|(language, template)| (language.to_string(), template.to_string()));
    assert_eq!(declared, wanted);
    let shell = form("shell-trace-comment");
    assert_eq!(value(&shell, "syntax"), "comment");
    let globs: Vec<&str> = shell
        .iter()
        .skip_while(|line| *line != "entry_paths:")
        .skip(1)
        .map(String::as_str)
        .collect();
    assert_eq!(
        globs,
        ["- 'scripts/audits/**/*.sh'", "- 'selftest/**/run.sh'"]
    );
}

#[trace("FR-004-AC-44")]
#[test]
fn c_and_cpp_forms_are_declared_as_macro_markers() {
    let c = form("c-trace-macro");
    let cpp = form("cpp-trace-macro");
    for (lines, language) in [(&c, "c"), (&cpp, "cpp")] {
        assert_eq!(value(lines, "language"), language);
        assert_eq!(value(lines, "syntax"), "c_macro");
        assert_eq!(value(lines, "template"), "IX_TRACE({ids});");
        assert!(!lines.iter().any(|line| line.starts_with("entry_paths")));
    }
    assert_eq!(value(&c, "pattern"), value(&cpp, "pattern"));
    let manifest =
        fs::read_to_string(root().join("spec_artifacts_process/manifest.yaml")).expect("manifest");
    // One marker and one `implements` form for each language, and no other.
    for language in ["c", "cpp"] {
        let line = format!("      language: {language}\n");
        assert_eq!(manifest.matches(&line).count(), 2, "{language}");
    }
}

#[trace("FR-004-AC-47")]
#[test]
fn c_and_cpp_implements_forms_follow_the_test_forms() {
    let manifest =
        fs::read_to_string(root().join("spec_artifacts_process/manifest.yaml")).expect("manifest");
    let declared = |name: &str| manifest.find(&format!("\n    - name: {name}\n"));
    let implements = manifest.find("\n    implements:\n").expect("implements");
    let formalizes = manifest.find("\n    formalizes:\n").expect("formalizes");
    let test_pattern = value(&form("c-trace-macro"), "pattern");
    for (name, language) in [("c-implements-macro", "c"), ("cpp-implements-macro", "cpp")] {
        let at = declared(name).unwrap_or_else(|| panic!("no form {name}"));
        assert!(implements < at && at < formalizes, "{name}");
        let lines = form(name);
        assert_eq!(value(&lines, "language"), language);
        assert_eq!(value(&lines, "syntax"), "c_macro");
        assert_eq!(value(&lines, "template"), "IX_IMPLEMENTS({ids});");
        assert_eq!(
            value(&lines, "pattern"),
            test_pattern.replacen("IX_TRACE", "IX_IMPLEMENTS", 1)
        );
        assert!(!lines.iter().any(|line| line.starts_with("entry_paths")));
    }
}

/// `count` copies of the quoted criterion `n`, as the arguments of a mark.
fn repeated(n: u32, count: usize) -> String {
    vec![format!("\"FR-001-AC-{n}\""); count].join(", ")
}

#[trace("FR-004-AC-45")]
#[test]
fn marked_c_tests_bind_the_listed_ids() {
    let template = value(&form("c-trace-macro"), "template");
    let rendered = template.replace("{ids}", "\"FR-001-AC-1\", \"TC-1\"");
    let sixteen = format!("IX_TRACE({});\nvoid most(void) {{}}", repeated(12, 16));
    let source = unity(&[
        ("rendered", &format!("{rendered}\nvoid rendered(void) {{}}")),
        (
            "several",
            "IX_TRACE(\"FR-001-AC-2\", \"FR-001-AC-3\",\"FR-001-AC-4\");\nvoid several(void) {}",
        ),
        (
            "lined",
            "IX_TRACE (\n    \"FR-001-AC-5\", // \"FR-001-AC-20\"\n    \"FR-001-AC-6\"\n) ;\nvoid lined(void) {}",
        ),
        (
            "stacked",
            "IX_TRACE(\"FR-001-AC-7\");\nIX_TRACE(\"FR-001-AC-8\");\nvoid stacked(void) {}",
        ),
        (
            "apart",
            "IX_TRACE(\"FR-001-AC-9\");\n\n/** Lights the lamp. */\n\nvoid apart(void) {}",
        ),
        ("most", &sixteen),
    ]);
    let crlf =
        unity(&[("crlf", "IX_TRACE(\"FR-001-AC-10\");\nvoid crlf(void) {}")]).replace('\n', "\r\n");
    assert_eq!(
        claims(
            "c-forms",
            &[("tests/forms.c", &source), ("tests/crlf.c", &crlf)]
        ),
        expected(
            "c-trace-macro",
            &[
                ("rendered", 1),
                ("several", 2),
                ("several", 3),
                ("several", 4),
                ("lined", 5),
                ("lined", 6),
                ("stacked", 7),
                ("stacked", 8),
                ("apart", 9),
                ("most", 12),
                ("crlf", 10),
            ]
        )
    );
}

#[trace("FR-004-AC-45")]
#[test]
fn marked_cpp_tests_bind_the_listed_ids() {
    let google = "#include <gtest/gtest.h>\n\n\
        IX_TRACE(\"FR-001-AC-1\");\nTEST(Lamp, Lights) {}\n\n\
        IX_TRACE(\"FR-001-AC-2\", \"FR-001-AC-3\");\nTEST(Lamp, Dark) {}\n";
    let cpputest = "#include <CppUTest/TestHarness.h>\n\nTEST_GROUP(Door) {};\n\n\
        IX_TRACE(\"FR-001-AC-4\", \"TC-1\");\nTEST(Door, Opens) {}\n";
    assert_eq!(
        claims(
            "cpp-forms",
            &[
                ("tests/google.cpp", google),
                ("tests/cpputest.cpp", cpputest)
            ]
        ),
        expected(
            "cpp-trace-macro",
            &[
                ("Lamp.Lights", 1),
                ("Lamp.Dark", 2),
                ("Lamp.Dark", 3),
                ("Door.Opens", 4),
            ]
        )
    );
}

/// Text above a test that names an id and is no mark of it, in C and in C++.
fn near_misses() -> Vec<String> {
    let mut misses: Vec<String> = [
        "// trace: FR-001-AC-2",
        "/* trace: \"FR-001-AC-3\" */",
        "// IX_TRACE(\"FR-001-AC-4\");",
        "/* IX_TRACE(\"FR-001-AC-5\"); */",
        "IX_IMPLEMENTS(\"FR-001-AC-6\");",
        "MY_IX_TRACE(\"FR-001-AC-7\");",
        "IX_TRACE(\"FR-001-AC-8\", CASE_1);",
        "IX_TRACE(L\"FR-001-AC-10\");",
        "IX_TRACE(\"FR-001-AC-11\" \"\");",
        "IX_TRACE(\"see FR-001-AC-12\");",
        "IX_TRACE(\"FR-001-AC-13 FR-001-AC-14\");",
        "IX_TRACE(\"FR-001-AC-15\\n\");",
        "#define TAG IX_TRACE(\"FR-001-AC-16\");",
        "IX_TRACE(\"{ids}\");",
        "IX_TRACE(\"FR-001-AC-17\");\nint count;",
        "const char *tag = \"IX_TRACE(\\\"FR-001-AC-18\\\");\";",
    ]
    .map(str::to_string)
    .to_vec();
    misses.push(format!("IX_TRACE({});", repeated(19, 17)));
    misses
}

/// The near misses as `(name, definition)` pairs, each defined by `define`
/// from a name and a body, followed by one marked control.
fn near_miss_tests(define: fn(&str, &str) -> String) -> Vec<(String, String)> {
    let mut tests: Vec<(String, String)> = near_misses()
        .iter()
        .enumerate()
        .map(|(n, text)| {
            let name = format!("near_{n}");
            let definition = format!("{text}\n{}", define(&name, ""));
            (name, definition)
        })
        .collect();
    let inside = define("inside", "\n    IX_TRACE(\"FR-001-AC-20\");\n");
    let control = format!("IX_TRACE(\"FR-001-AC-1\");\n{}", define("control", ""));
    for (name, definition) in [("inside", inside), ("control", control)] {
        tests.push((name.to_string(), definition));
    }
    tests
}

fn c_definition(name: &str, body: &str) -> String {
    format!("void {name}(void) {{{body}}}")
}

fn cpp_definition(name: &str, body: &str) -> String {
    format!("TEST(Near, {name}) {{{body}}}")
}

/// A Unity file and a GoogleTest file holding the same `(name, definition)`s.
fn both_languages(c: &[(String, String)], cpp: &[(String, String)]) -> [(&'static str, String); 2] {
    let c: Vec<(&str, &str)> = c
        .iter()
        .map(|(name, definition)| (name.as_str(), definition.as_str()))
        .collect();
    let mut google = String::from("#include <gtest/gtest.h>\n\n");
    for (_, definition) in cpp {
        google.push_str(definition);
        google.push_str("\n\n");
    }
    [("tests/near.c", unity(&c)), ("tests/near.cpp", google)]
}

#[trace("FR-004-AC-46")]
#[test]
fn near_misses_above_c_and_cpp_tests_bind_nothing() {
    let sources = both_languages(
        &near_miss_tests(c_definition),
        &near_miss_tests(cpp_definition),
    );
    let files: Vec<(&str, &str)> = sources
        .iter()
        .map(|(path, source)| (*path, source.as_str()))
        .collect();
    let mut wanted = expected("c-trace-macro", &[("control", 1)]);
    wanted.extend(expected("cpp-trace-macro", &[("Near.control", 1)]));
    wanted.sort();
    assert_eq!(claims("near-misses", &files), wanted);
}

#[trace("FR-004-AC-46")]
#[test]
fn a_trailing_comma_leaves_the_file_unread_and_reported() {
    let c = unity(&[("near", "IX_TRACE(\"FR-001-AC-9\",);\nvoid near(void) {}")]);
    let cpp = "#include <gtest/gtest.h>\n\nIX_TRACE(\"FR-001-AC-9\",);\nTEST(Near, comma) {}\n";
    let files = [("tests/comma.c", c.as_str()), ("tests/comma.cpp", cpp)];
    assert_eq!(claims("comma", &files), Vec::<String>::new());
    let report = run("comma-unread", &["coverage", "--json"], &files);
    let mut unread: Vec<(&str, &str)> = report["unread_sources"]
        .as_array()
        .unwrap_or_else(|| panic!("no unread_sources in {report}"))
        .iter()
        .map(|source| {
            let text = |key: &str| source[key].as_str().unwrap_or_default();
            (text("path"), text("reason"))
        })
        .collect();
    unread.sort();
    assert_eq!(
        unread,
        [
            ("tests/comma.c", "unparseable"),
            ("tests/comma.cpp", "unparseable")
        ]
    );
}

/// The `range-in-trace-tag` diagnostics of `quire coverage` over `files`.
fn ranges_reported(name: &str, files: &[(&str, &str)]) -> Vec<String> {
    let report = run(name, &["coverage", "--json"], files);
    report["diagnostics"]
        .as_array()
        .expect("diagnostics")
        .iter()
        .filter(|d| d["reason"] == "range-in-trace-tag")
        .map(Value::to_string)
        .collect()
}

#[trace("FR-004-AC-46")]
#[test]
fn a_range_in_a_c_or_cpp_test_mark_binds_nothing_and_is_reported() {
    let ranged = |define: fn(&str, &str) -> String| -> Vec<(String, String)> {
        let mark = "IX_TRACE(\"FR-001-AC-1..FR-001-AC-3\");";
        vec![(
            "ranged".to_string(),
            format!("{mark}\n{}", define("ranged", "")),
        )]
    };
    let sources = both_languages(&ranged(c_definition), &ranged(cpp_definition));
    let files: Vec<(&str, &str)> = sources
        .iter()
        .map(|(path, source)| (*path, source.as_str()))
        .collect();
    assert_eq!(claims("range-claims", &files), Vec::<String>::new());
    let reported = ranges_reported("range-report", &files);
    for (path, _) in &files {
        assert!(
            reported
                .iter()
                .any(|d| d.contains(path) && d.contains("FR-001-AC-1..FR-001-AC-3")),
            "{path}: {reported:?}"
        );
    }
}

const C_CODE: &str = r#"#include "pump.h"

IX_IMPLEMENTS("FR-001-AC-1");
int pump_start(void) { return 0; }

IX_IMPLEMENTS("FR-001-AC-2", "FR-001-AC-3");
static int pump_stop(void) { return 0; }

/** Sets the speed. */
IX_IMPLEMENTS("FR-001-AC-4",
              "FR-001-AC-5");
void
pump_speed(int speed)
{
    (void)speed;
}

IX_IMPLEMENTS("FR-001");
struct pump { int on; };

IX_IMPLEMENTS("FR-001-AC-12");
union pump_value { int raw; float bar; };

IX_IMPLEMENTS("FR-001-AC-13");
enum pump_state { PUMP_OFF, PUMP_ON };
"#;

const CPP_CODE: &str = r#"IX_IMPLEMENTS("FR-001-AC-14");
namespace plant {

IX_IMPLEMENTS("FR-001-AC-6");
class Pump {
 public:
  IX_IMPLEMENTS("FR-001-AC-7");
  void start() { on_ = true; }
  void stop();

 private:
  bool on_ = false;
};

}  // namespace plant

IX_IMPLEMENTS("FR-001-AC-8");
void plant::Pump::stop() { on_ = false; }

IX_IMPLEMENTS("FR-001-AC-9");
int speed() { return 3; }

IX_IMPLEMENTS("FR-001-AC-15");
struct Flow { int litres; };

IX_IMPLEMENTS("FR-001-AC-16");
union Reading { int raw; float bar; };

IX_IMPLEMENTS("FR-001-AC-17");
enum class State { off, on };
"#;

/// A Unity and a GoogleTest file whose test is marked as code.
fn marked_tests() -> [(&'static str, String); 2] {
    let c = unity(&[(
        "marked_test",
        "IX_IMPLEMENTS(\"FR-001-AC-2\");\nvoid marked_test(void) {}",
    )]);
    let cpp = "#include <gtest/gtest.h>\n\n\
        IX_IMPLEMENTS(\"FR-001-AC-2\");\nTEST(Pump, Starts) {}\n";
    [("tests/marked.c", c), ("tests/marked.cpp", cpp.to_string())]
}

#[trace("FR-004-AC-48")]
#[test]
fn marked_c_and_cpp_code_implements_the_listed_ids() {
    let template = value(&form("c-implements-macro"), "template");
    let rendered = format!(
        "{}\nint rendered(void) {{ return 0; }}\n",
        template.replace("{ids}", "\"FR-001-AC-10\", \"FR-001-AC-11\"")
    );
    let files = [
        ("src/pump.c", C_CODE),
        ("src/pump.cpp", CPP_CODE),
        ("src/rendered.c", rendered.as_str()),
    ];
    let mut wanted = expected(
        "c-implements-macro",
        &[
            ("pump_start", 1),
            ("pump_stop", 2),
            ("pump_stop", 3),
            ("pump_speed", 4),
            ("pump_speed", 5),
            ("rendered", 10),
            ("rendered", 11),
            ("pump_value", 12),
            ("pump_state", 13),
        ],
    );
    wanted.push("pump FR-001 c-implements-macro".to_string());
    wanted.extend(expected(
        "cpp-implements-macro",
        &[
            ("plant.Pump", 6),
            ("plant.Pump.start", 7),
            ("plant.Pump.stop", 8),
            ("speed", 9),
            ("plant", 14),
            ("Flow", 15),
            ("Reading", 16),
            ("State", 17),
        ],
    ));
    wanted.sort();
    assert_eq!(relations("implements", "code", &files), wanted);

    let tests = marked_tests();
    let mut files = files.to_vec();
    files.extend(tests.iter().map(|(path, source)| (*path, source.as_str())));
    assert_eq!(
        claims("marks-are-no-evidence", &files),
        Vec::<String>::new()
    );
}

/// `rows` in the C form and in the C++ form, sorted.
fn in_both_forms(rows: &[(&str, u32)]) -> Vec<String> {
    let mut claims = expected("c-implements-macro", rows);
    claims.extend(expected("cpp-implements-macro", rows));
    claims.sort();
    claims
}

/// Text above a function that names an id and is no mark of it.
const NO_MARKS: &[&str] = &[
    "// FR-001-AC-2",
    "// implements: FR-001-AC-2",
    "/* implements: \"FR-001-AC-2\" */",
    "// IX_IMPLEMENTS(\"FR-001-AC-2\");",
    "IX_TRACE(\"FR-001-AC-2\");",
    "MY_IX_IMPLEMENTS(\"FR-001-AC-2\");",
    "IX_IMPLEMENTS(\"see FR-001-AC-2\");",
    "IX_IMPLEMENTS(\"FR-001-AC-2\");\nint declared(int speed);",
];

#[trace("FR-004-AC-49")]
#[test]
fn other_text_marks_no_c_or_cpp_code() {
    let mut code = String::new();
    for (n, text) in NO_MARKS.iter().enumerate() {
        code.push_str(&format!("{text}\nint near_{n}(void) {{ return 0; }}\n\n"));
    }
    code.push_str(
        "int inside(void) {\n    IX_IMPLEMENTS(\"FR-001-AC-2\");\n    return 0;\n}\n\n\
         const char *literal(void) {\n    return \"IX_IMPLEMENTS(\\\"FR-001-AC-2\\\");\";\n}\n\n\
         IX_IMPLEMENTS(\"FR-001-AC-1\");\nint control(void) { return 0; }\n",
    );
    let tests = marked_tests();
    let mut files = vec![
        ("src/near.c", code.as_str()),
        ("src/near.cpp", code.as_str()),
    ];
    files.extend(tests.iter().map(|(path, source)| (*path, source.as_str())));
    assert_eq!(
        relations("implements", "no-marks", &files),
        in_both_forms(&[("control", 1)])
    );
}

#[trace("FR-004-AC-50")]
#[test]
fn comments_and_blank_lines_below_a_mark_change_nothing() {
    let source = "IX_IMPLEMENTS(\"FR-001-AC-1\");\n\n\
        // Starts the pump.\n\nint apart(void) { return 0; }\n\n\
        IX_IMPLEMENTS(\"FR-001-AC-2\");\n// Call it once.\n\
        IX_IMPLEMENTS(\"FR-001-AC-3\");\nint stacked(void) { return 0; }\n";
    let files = [("src/apart.c", source), ("src/apart.cpp", source)];
    assert_eq!(
        relations("implements", "apart", &files),
        in_both_forms(&[("apart", 1), ("stacked", 2), ("stacked", 3)])
    );
}

#[trace("FR-004-AC-51")]
#[test]
fn a_mark_needs_a_named_definition() {
    let source = "IX_IMPLEMENTS(\"FR-001-AC-1\");\ntypedef struct { int on; } pump_t;\n\n\
        IX_IMPLEMENTS(\"FR-001-AC-2\");\ntypedef union { int raw; float bar; } value_t;\n\n\
        IX_IMPLEMENTS(\"FR-001-AC-3\");\ntypedef enum { OFF, ON } state_t;\n\n\
        IX_IMPLEMENTS(\"FR-001-AC-4\");\ntypedef struct valve { int open; } valve_t;\n\n\
        IX_IMPLEMENTS(\"FR-001-AC-5\");\ntypedef struct { int on; } *pump_ref;\n\n\
        IX_IMPLEMENTS(\"FR-001-AC-6\");\ntypedef struct { int on; } pump_bank[4];\n";
    let cpp = format!("{source}\nIX_IMPLEMENTS(\"FR-001-AC-7\");\nnamespace {{ int hidden; }}\n");
    let files = [("src/unnamed.c", source), ("src/unnamed.cpp", cpp.as_str())];
    assert_eq!(
        relations("implements", "unnamed", &files),
        in_both_forms(&[("pump_t", 1), ("value_t", 2), ("state_t", 3), ("valve", 4)])
    );
}

#[trace("FR-004-AC-49")]
#[test]
fn a_range_in_a_c_or_cpp_code_mark_binds_nothing_and_is_reported() {
    let source = "IX_IMPLEMENTS(\"FR-001-AC-1..FR-001-AC-3\");\nint ranged(void) { return 0; }\n";
    let files = [("src/ranged.c", source), ("src/ranged.cpp", source)];
    assert_eq!(
        relations("implements", "marked-range", &files),
        Vec::<String>::new()
    );
    let reported = ranges_reported("marked-range-report", &files);
    for (path, _) in files {
        assert!(
            reported
                .iter()
                .any(|d| d.contains(path) && d.contains("FR-001-AC-1..FR-001-AC-3")),
            "{path}: {reported:?}"
        );
    }
}

#[trace("FR-004-AC-52")]
#[test]
fn ada_forms_are_declared_as_comment_forms() {
    let manifest =
        fs::read_to_string(root().join("spec_artifacts_process/manifest.yaml")).expect("manifest");
    for (name, template) in [
        ("ada-trace-comment", "-- trace: {ids}"),
        ("ada-implements-comment", "-- implements: {ids}"),
    ] {
        let lines = form(name);
        assert_eq!(value(&lines, "language"), "ada");
        assert_eq!(value(&lines, "syntax"), "comment");
        assert_eq!(value(&lines, "template"), template);
        assert!(!lines.iter().any(|line| line.starts_with("entry_paths")));
    }
    assert_eq!(
        value(&form("ada-implements-comment"), "pattern"),
        value(&form("ada-trace-comment"), "pattern").replacen("trace:", "implements:", 1)
    );
    let formalizes = &manifest[manifest.find("\n    formalizes:\n").expect("formalizes")..];
    let formalizes = &formalizes[..formalizes.find("\n  status:\n").expect("status")];
    assert!(!formalizes.contains("language: ada\n"));
}

const ADA_TESTS: &str = "\
package body Lamp_Tests is

   --  trace: FR-001-AC-1, FR-001-AC-2
   procedure Test_Lights is
   begin
      null;
   end Test_Lights;

   -- trace: \"FR-001-AC-3\"
   procedure Test_Quoted is
   begin
      null;
   end Test_Quoted;

   --  trace: FR-001-AC-4

   procedure Test_Blank_Line is
      S : constant String := \"-- trace: FR-001-AC-5\";
   begin
      null;
   end Test_Blank_Line;

   --  the test of trace: FR-001-AC-6
   procedure Test_Other_Text is
   begin
      null;
   end Test_Other_Text;

   X : Integer;  -- trace: FR-001-AC-7
   procedure Test_Trailing is
   begin
      null;
   end Test_Trailing;

   -- trace: FR-001-AC-11 and more
   procedure Test_Text_After is
   begin
      null;
   end Test_Text_After;

end Lamp_Tests;
";

const ADA_CODE: &str = "\
--  implements: FR-001-AC-8
package Lamp is

   -- implements: FR-001-AC-9
   procedure Light;

   --  Implements: FR-001-AC-10
   procedure Capital;

   -- implements: FR-001-AC-12 and more
   procedure Text_After;

end Lamp;
";

#[trace("FR-004-AC-53")]
#[test]
fn ada_tags_bind_from_the_comment_above() {
    let files = [
        ("tests/lamp_tests.adb", ADA_TESTS),
        ("src/lamp.ads", ADA_CODE),
    ];
    assert_eq!(
        claims("ada-verifies", &files),
        expected(
            "ada-trace-comment",
            &[
                ("Lamp_Tests.Test_Lights", 1),
                ("Lamp_Tests.Test_Lights", 2),
                ("Lamp_Tests.Test_Quoted", 3),
            ]
        )
    );
    assert_eq!(
        relations("implements", "ada-implements", &files),
        expected("ada-implements-comment", &[("Lamp", 8), ("Lamp.Light", 9)])
    );
}

#[test]
#[trace("FR-004-AC-54")]
fn javascript_files_bind_through_the_typescript_forms() {
    const EXTENSIONS: [&str; 6] = ["js", "mjs", "cjs", "jsx", "mts", "cts"];
    let files: Vec<(String, String)> = EXTENSIONS
        .iter()
        .zip(1..)
        .flat_map(|(extension, n)| {
            [
                (
                    format!("tests/case_{extension}.test.{extension}"),
                    format!("it('case {extension}', () => {{\n  trace(\"FR-001-AC-{n}\");\n}});\n"),
                ),
                (
                    format!("src/code_{extension}.{extension}"),
                    format!(
                        "export const run_{extension} = implementing(\"FR-001-AC-{n}\")(() => 1);\n"
                    ),
                ),
            ]
        })
        .collect();
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();

    let rows = |prefix: &str, form: &str| {
        let symbols: Vec<String> = EXTENSIONS.iter().map(|e| format!("{prefix}{e}")).collect();
        let rows: Vec<(&str, u32)> = symbols.iter().map(String::as_str).zip(1..).collect();
        expected(form, &rows)
    };

    assert_eq!(
        claims("javascript-verifies", &files),
        rows("case ", "ts-trace-helper")
    );
    assert_eq!(
        relations("implements", "javascript-implements", &files),
        rows("run_", "typescript-implements-wrapper")
    );
    assert!(
        !fs::read_to_string(root().join("spec_artifacts_process/manifest.yaml"))
            .expect("manifest")
            .contains("language: javascript\n")
    );
}

#[trace("FR-004-AC-55")]
#[test]
fn csharp_forms_are_declared_as_attribute_markers() {
    for (name, template) in [
        ("csharp-trace-attribute", "[Trace({ids})]"),
        ("csharp-implements-attribute", "[Implements({ids})]"),
    ] {
        let lines = form(name);
        assert_eq!(value(&lines, "language"), "csharp");
        assert_eq!(value(&lines, "syntax"), "csharp_attribute");
        assert_eq!(value(&lines, "template"), template);
        assert!(!lines.iter().any(|line| line.starts_with("entry_paths")));
    }
    assert_eq!(
        value(&form("csharp-implements-attribute"), "pattern"),
        value(&form("csharp-trace-attribute"), "pattern").replacen(
            "Trace(?:Attribute)",
            "Implements(?:Attribute)",
            1
        )
    );
    let manifest =
        fs::read_to_string(root().join("spec_artifacts_process/manifest.yaml")).expect("manifest");
    assert_eq!(manifest.matches("\n      language: csharp\n").count(), 2);
}

const CSHARP_TESTS: &str = r#"namespace Plant;

public class PumpTests
{
    [Fact, Trace("FR-001-AC-1", "FR-001-AC-2")]
    public void Xunit() { }

    [Test]
    [IxTrace.TraceAttribute ("FR-001-AC-3")]
    public void Nunit() { }

    [TestMethod]
    [global::IxTrace.Trace(
        "FR-001-AC-4")]
    public void Mstest() { }

    [TestCase<int>(1), Trace("FR-001-AC-5")]
    public void Generic(int n) { }
}
"#;

const CSHARP_CODE: &str = r#"namespace Plant;

[Implements("FR-001-AC-6")]
public sealed class Pump
{
    [Implements("FR-001-AC-7", "FR-001-AC-8")]
    public void Start() { }
}
"#;

#[trace("FR-004-AC-56", "FR-004-AC-57")]
#[test]
fn csharp_attributes_bind_tests_and_code() {
    let files = [
        ("tests/PumpTests.cs", CSHARP_TESTS),
        ("src/Pump.cs", CSHARP_CODE),
    ];
    assert_eq!(
        claims("csharp-verifies", &files),
        expected(
            "csharp-trace-attribute",
            &[
                ("Plant.PumpTests.Xunit", 1),
                ("Plant.PumpTests.Xunit", 2),
                ("Plant.PumpTests.Nunit", 3),
                ("Plant.PumpTests.Mstest", 4),
                ("Plant.PumpTests.Generic", 5),
            ]
        )
    );
    assert_eq!(
        relations("implements", "csharp-implements", &files),
        expected(
            "csharp-implements-attribute",
            &[
                ("Plant.Pump", 6),
                ("Plant.Pump.Start", 7),
                ("Plant.Pump.Start", 8),
            ]
        )
    );
}

const CSHARP_NEAR: &str = r#"public class NearTests
{
    const string Id = "FR-001-AC-1";

    // [Trace("FR-001-AC-2")]
    /// <summary>[Trace("FR-001-AC-3")]</summary>
    [Fact]
    public void Commented() { var s = "[Trace(\"FR-001-AC-4\")]"; }

#if false
    [Fact, Trace("FR-001-AC-5")]
    public void Disabled() { }
#endif

    [Fact, Trace(Id)]
    public void Constant() { }

    [Fact, Trace(@"FR-001-AC-6")]
    public void Verbatim() { }

    [Trace("FR-001-AC-7")]
    public void NotATest() { }

    [Fact, Implements("FR-001-AC-8")]
    public void ImplementsOnATest() { }

    [Fact, Trace("FR-001-AC-9")]
    public void Control() { }

#if LEGACY
    [Fact, Trace("FR-001-AC-10")]
    public void UndefinedSymbol() { }
#endif
}
"#;

#[trace("FR-004-AC-58")]
#[test]
fn other_text_binds_nothing_in_csharp() {
    let files = [("tests/NearTests.cs", CSHARP_NEAR)];
    assert_eq!(
        claims("csharp-near", &files),
        expected(
            "csharp-trace-attribute",
            &[("NearTests.Control", 9), ("NearTests.UndefinedSymbol", 10)]
        )
    );
    assert_eq!(
        relations("implements", "csharp-near-implements", &files),
        Vec::<String>::new()
    );
}

#[trace("FR-004-AC-59")]
#[test]
fn java_forms_are_declared_as_annotation_markers() {
    for (name, template) in [
        ("java-trace-annotation", "@Trace({ {ids} })"),
        ("java-implements-annotation", "@Implements({ {ids} })"),
    ] {
        let lines = form(name);
        assert_eq!(value(&lines, "language"), "java");
        assert_eq!(value(&lines, "syntax"), "java_annotation");
        assert_eq!(value(&lines, "template"), template);
        assert!(!lines.iter().any(|line| line.starts_with("entry_paths")));
    }
    assert_eq!(
        value(&form("java-implements-annotation"), "pattern"),
        value(&form("java-trace-annotation"), "pattern").replacen("Trace\\s", "Implements\\s", 1)
    );
    let manifest =
        fs::read_to_string(root().join("spec_artifacts_process/manifest.yaml")).expect("manifest");
    assert_eq!(manifest.matches("\n      language: java\n").count(), 2);
}

const JAVA_TESTS: &str = r#"package plant;

class PumpTest {
    @Test
    @Trace({"FR-001-AC-1", "FR-001-AC-2"})
    void list() { }

    @ParameterizedTest
    @io.github.agentix.trace.Trace("FR-001-AC-3")
    void qualified(int n) { }

    @Trace ( { "FR-001-AC-4", } ) @RepeatedTest(2) void spaced() { }

    @org.junit.jupiter.api.Test
    @Trace(
        "FR-001-AC-5")
    void multiline() { }
}
"#;

const JAVA_CODE: &str = r#"package plant;

@Implements("FR-001-AC-6")
public final class Pump {
    @Implements({"FR-001-AC-7", "FR-001-AC-8"})
    public void start() { }

    @io.github.agentix.trace.Implements("FR-001-AC-9")
    Pump() { }
}

@Implements("FR-001-AC-10")
record Frame(int size) { }
"#;

#[trace("FR-004-AC-60", "FR-004-AC-61")]
#[test]
fn java_annotations_bind_tests_and_code() {
    let files = [
        ("src/test/java/plant/PumpTest.java", JAVA_TESTS),
        ("src/main/java/plant/Pump.java", JAVA_CODE),
    ];
    assert_eq!(
        claims("java-verifies", &files),
        expected(
            "java-trace-annotation",
            &[
                ("plant.PumpTest.list", 1),
                ("plant.PumpTest.list", 2),
                ("plant.PumpTest.qualified", 3),
                ("plant.PumpTest.spaced", 4),
                ("plant.PumpTest.multiline", 5),
            ]
        )
    );
    assert_eq!(
        relations("implements", "java-implements", &files),
        expected(
            "java-implements-annotation",
            &[
                ("plant.Pump", 6),
                ("plant.Pump.start", 7),
                ("plant.Pump.start", 8),
                ("plant.Pump.Pump", 9),
                ("plant.Frame", 10),
            ]
        )
    );
}

const JAVA_NEAR: &str = r#"class NearTest {
    static final String ID = "FR-001-AC-1";

    // @Trace("FR-001-AC-2")
    /** @Trace("FR-001-AC-3") */
    @Test
    void commented() { String s = "@Trace(\"FR-001-AC-4\")"; }

    String block = """
        @Implements("FR-001-AC-5")
        """;

    @Test @Trace(ID)
    void constant() { }

    @Test @Trace({"FR-001-AC-6", ID})
    void constantInList() { }

    @Test @Trace("FR-001-AC-7" + "")
    void concatenation() { }

    @Test @Trace("""
        FR-001-AC-8""")
    void textBlock() { }

    @Test @Trace(value = "FR-001-AC-9")
    void named() { }

    @Test @Trace(operationName = "FR-001-AC-10")
    void otherNamed() { }

    @Implements(FR.class)
    void classLiteral() { }

    @Implements(value = "FR-001-AC-11")
    void namedOnCode() { }

    @Implements("""
        FR-001-AC-12""")
    void textBlockOnCode() { }

    @Implements(ID)
    void constantOnCode() { }

    @Test @Tag("FR-001-AC-13")
    void otherAnnotation() { }

    @Test @Other.Trace("FR-001-AC-14")
    void otherQualifier() { }

    @Trace("FR-001-AC-15")
    void notATest() { }

    @Test @Implements("FR-001-AC-16")
    void implementsOnATest() { }

    @Implements("FR-001-AC-17")
    int field;

    void parameter(@Implements("FR-001-AC-18") int n) { }

    @Test @Trace("FR-001-AC-19")
    void control() { }

    @Implements("FR-001-AC-20")
    void controlCode() { }
}
"#;

#[trace("FR-004-AC-62")]
#[test]
fn other_text_binds_nothing_in_java() {
    let files = [("src/test/java/NearTest.java", JAVA_NEAR)];
    assert_eq!(
        claims("java-near", &files),
        expected("java-trace-annotation", &[("NearTest.control", 19)])
    );
    assert_eq!(
        relations("implements", "java-near-implements", &files),
        expected(
            "java-implements-annotation",
            &[("NearTest.controlCode", 20)]
        )
    );
    // By file, so that a mark read as an id outside FR-001, such as `FR.class`, shows too.
    let by_file = ["--file", "src/test/java/NearTest.java"];
    assert_eq!(
        query("verifies", "java-near-file", &by_file, &files),
        expected("java-trace-annotation", &[("NearTest.control", 19)])
    );
    assert_eq!(
        query("implements", "java-near-file-implements", &by_file, &files),
        expected(
            "java-implements-annotation",
            &[("NearTest.controlCode", 20)]
        )
    );
}

#[trace("FR-004-AC-63")]
#[test]
fn go_forms_are_declared_as_a_call_and_a_directive() {
    for (name, syntax, template) in [
        ("go-trace-call", "go_call", "ixtrace.Verifies(t, {ids})"),
        (
            "go-implements-directive",
            "comment",
            "//ix:implements {ids}",
        ),
    ] {
        let lines = form(name);
        assert_eq!(value(&lines, "language"), "go");
        assert_eq!(value(&lines, "syntax"), syntax);
        assert_eq!(value(&lines, "template"), template);
        assert!(!lines.iter().any(|line| line.starts_with("entry_paths")));
    }
    let manifest =
        fs::read_to_string(root().join("spec_artifacts_process/manifest.yaml")).expect("manifest");
    assert_eq!(manifest.matches("\n      language: go\n").count(), 2);
}

#[trace("FR-004-AC-64")]
#[test]
fn go_calls_bind_tests() {
    let rendered = value(&form("go-trace-call"), "template")
        .replace("{ids}", "\"FR-001-AC-1\", \"FR-001-AC-2\"");
    let source = format!(
        r#"package plant

func TestRendered(t *testing.T) {{
	{rendered}
}}

func TestRawAndMultiline(t *testing.T) {{
	ixtrace.Verifies(
		t, // the test
		`FR-001-AC-3`,
	)
}}

func TestSubtests(t *testing.T) {{
	t.Run("a", func(u *testing.T) {{ ixtrace.Verifies(u, "FR-001-AC-4") }})
	defer func() {{ ixtrace.Verifies(t, "FR-001-AC-5") }}()
}}

func BenchmarkPump(b *testing.B) {{
	ixtrace.Verifies(b, "FR-001-AC-6")
}}

func FuzzPump(f *testing.F) {{
	f.Fuzz(func(t *testing.T, data []byte) {{ ixtrace.Verifies(t, "FR-001-AC-7") }})
}}
"#
    );
    assert_eq!(
        claims("go-verifies", &[("plant/pump_test.go", source.as_str())]),
        expected(
            "go-trace-call",
            &[
                ("TestRendered", 1),
                ("TestRendered", 2),
                ("TestRawAndMultiline", 3),
                ("TestSubtests", 4),
                ("TestSubtests", 5),
                ("BenchmarkPump", 6),
                ("FuzzPump", 7),
            ]
        )
    );
}

#[trace("FR-004-AC-65")]
#[test]
fn go_directives_bind_code() {
    let rendered = value(&form("go-implements-directive"), "template")
        .replace("{ids}", "FR-001-AC-1, FR-001-AC-2");
    let source = format!(
        r#"package plant

{rendered}
func Start() {{}}

// Stop halts the pump.
//
//ix:implements FR-001-AC-3
func (p *Pump) Stop() {{}}

//ix:implements FR-001-AC-4
type Pump struct{{}}

type (
	//ix:implements FR-001-AC-5
	Frame int
	Other int
)
"#
    );
    assert_eq!(
        relations(
            "implements",
            "go-implements",
            &[("plant/pump.go", source.as_str())]
        ),
        expected(
            "go-implements-directive",
            &[
                ("Start", 1),
                ("Start", 2),
                ("Pump.Stop", 3),
                ("Pump", 4),
                ("Frame", 5),
            ]
        )
    );
}

const GO_NEAR_TESTS: &str = r#"package plant

const id = "FR-001-AC-1"

func TestNear(t *testing.T) {
	// ixtrace.Verifies(t, "FR-001-AC-2")
	s := `ixtrace.Verifies(t, "FR-001-AC-3")`
	_ = s
	ixtrace.Verifies(t, id)
	ixtrace.Verifies(t, "FR-001-AC-4", id)
	ixtrace.Verifies(t, "FR-001-AC-5"+"")
	ixtrace.Verifies(t, "FR\u002d001-AC-6")
	ixtrace.Verifies(t, "FR-001-AC-7..AC-8")
	ixtrace.Verifies(s.t, "FR-001-AC-9")
	tr.Verifies(t, "FR-001-AC-10")
	Verifies(t, "FR-001-AC-11")
	go ixtrace.Verifies(t, "FR-001-AC-12")
	defer ixtrace.Verifies(t, "FR-001-AC-13")
}

func helper(t *testing.T) {
	ixtrace.Verifies(t, "FR-001-AC-14")
}

func Testlower(t *testing.T) {
	ixtrace.Verifies(t, "FR-001-AC-15")
}

func TestControl(t *testing.T) {
	ixtrace.Verifies(t, "FR-001-AC-16")
}
"#;

const GO_NEAR_CODE: &str = r#"package plant

// ix:implements FR-001-AC-17
func Spaced() {}

/*ix:implements FR-001-AC-18*/
func Block() {}

//ix:implements FR-001-AC-19

func Parted() {}

func Trailing() {} //ix:implements FR-001-AC-20

func Body() {
	//ix:implements FR-001-AC-21
}

//ix:implements FR-001-AC-22
var level int

//ix:implements FR-001-AC-23
const limit = 1

//ix:implements FR-001-AC-24
type (
	A int
	B int
)

//ix:implements "FR-001-AC-25"
func Quoted() {}

//ix:implements FR-001-AC-26 and more
func Prose() {}

//ix:implements FR-001-AC-27
func Control() {}
"#;

#[trace("FR-004-AC-66")]
#[test]
fn other_text_binds_nothing_in_go() {
    let test = "//ix:implements FR-001-AC-28\nfunc TestMarked(t *testing.T) {}\n";
    let tests = format!("{GO_NEAR_TESTS}\n{test}");
    let files = [
        ("plant/near_test.go", tests.as_str()),
        ("plant/near.go", GO_NEAR_CODE),
    ];
    assert_eq!(
        claims("go-near", &files),
        expected("go-trace-call", &[("TestControl", 16)])
    );
    assert_eq!(
        relations("implements", "go-near-implements", &files),
        expected("go-implements-directive", &[("Control", 27)])
    );
}
