//! The C, C++ and Ada forms for tests and for code of this module, read by Quire.
//!
//! The Quire CLI under test must have the C and C++ adapters (quire-rs 0.73.1),
//! name an unnamed `typedef struct` after its typedef (quire-rs #872), and have
//! the Ada adapter (quire-rs #873). `QUIRE` names it.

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
    let report = run(
        name,
        &["trace", "--id", "FR-001", "--prefix", "--format", "json"],
        files,
    );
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
        ("c", "// trace: {ids}"),
        ("cpp", "// trace: {ids}"),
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
fn c_and_cpp_forms_are_declared_as_comment_markers() {
    let c = form("c-trace-comment");
    let cpp = form("cpp-trace-comment");
    for (lines, language) in [(&c, "c"), (&cpp, "cpp")] {
        assert_eq!(value(lines, "language"), language);
        assert_eq!(value(lines, "syntax"), "comment");
        assert_eq!(value(lines, "template"), "// trace: {ids}");
        assert!(!lines.iter().any(|line| line.starts_with("entry_paths")));
    }
    assert_eq!(value(&c, "pattern"), value(&cpp, "pattern"));
    let manifest =
        fs::read_to_string(root().join("spec_artifacts_process/manifest.yaml")).expect("manifest");
    let formalizes = &manifest[manifest.find("\n    formalizes:\n").expect("formalizes")..];
    let formalizes = &formalizes[..formalizes.find("\n  status:\n").expect("status")];
    assert!(!formalizes.contains("language: c\n"));
    assert!(!formalizes.contains("language: cpp\n"));
}

#[trace("FR-004-AC-47")]
#[test]
fn c_and_cpp_implements_forms_follow_the_test_forms() {
    let manifest =
        fs::read_to_string(root().join("spec_artifacts_process/manifest.yaml")).expect("manifest");
    let declared = |name: &str| manifest.find(&format!("\n    - name: {name}\n"));
    let implements = manifest.find("\n    implements:\n").expect("implements");
    let formalizes = manifest.find("\n    formalizes:\n").expect("formalizes");
    let test_pattern = value(&form("c-trace-comment"), "pattern");
    for (name, language) in [
        ("c-implements-comment", "c"),
        ("cpp-implements-comment", "cpp"),
    ] {
        let at = declared(name).unwrap_or_else(|| panic!("no form {name}"));
        assert!(implements < at && at < formalizes, "{name}");
        let lines = form(name);
        assert_eq!(value(&lines, "language"), language);
        assert_eq!(value(&lines, "syntax"), "comment");
        assert_eq!(value(&lines, "template"), "// implements: {ids}");
        assert_eq!(
            value(&lines, "pattern"),
            test_pattern.replacen("trace:", "implements:", 1)
        );
        assert!(!lines.iter().any(|line| line.starts_with("entry_paths")));
    }
}

#[trace("FR-004-AC-45")]
#[test]
fn tagged_c_tests_bind_the_listed_ids() {
    let template = value(&form("c-trace-comment"), "template");
    let bare = template.replace("{ids}", "FR-001-AC-1");
    let quoted = template.replace("{ids}", "\"FR-001-AC-2\", \"FR-001-AC-3\"");
    let source = unity(&[
        (
            "rendered_bare",
            &format!("{bare}\nvoid rendered_bare(void) {{}}"),
        ),
        (
            "rendered_quoted",
            &format!("{quoted}\nvoid rendered_quoted(void) {{}}"),
        ),
        (
            "several",
            "// trace: FR-001-AC-4, FR-001-AC-5,FR-001-AC-6\nvoid several(void) {}",
        ),
        ("block", "/* trace: FR-001-AC-7 */\nvoid block(void) {}"),
        (
            "tight_block",
            "/*trace:FR-001-AC-8,FR-001-AC-9*/\nvoid tight_block(void) {}",
        ),
        (
            "lined_block",
            "/*\n * trace: FR-001-AC-10\n */\nvoid lined_block(void) {}",
        ),
        (
            "doc_line",
            "/// trace: FR-001-AC-11\nvoid doc_line(void) {}",
        ),
        (
            "doc_block",
            "/** trace: FR-001-AC-12 */\nvoid doc_block(void) {}",
        ),
        (
            "beside_doc",
            "/** Lights the lamp. */\n// trace: FR-001-AC-13\nvoid beside_doc(void) {}",
        ),
        (
            "two_tags",
            "// trace: FR-001-AC-14\n// trace: FR-001-AC-15\nvoid two_tags(void) {}",
        ),
        (
            "stray_closer",
            "// trace: FR-001-AC-17 */\nvoid stray_closer(void) {}",
        ),
        (
            "between_prose",
            "// The lamp no longer\n// trace: FR-001-AC-18\n// flickers.\nvoid between_prose(void) {}",
        ),
    ]);
    let crlf =
        unity(&[("crlf", "// trace: FR-001-AC-16\nvoid crlf(void) {}")]).replace('\n', "\r\n");
    assert_eq!(
        claims(
            "c-forms",
            &[("tests/forms.c", &source), ("tests/crlf.c", &crlf)]
        ),
        expected(
            "c-trace-comment",
            &[
                ("rendered_bare", 1),
                ("rendered_quoted", 2),
                ("rendered_quoted", 3),
                ("several", 4),
                ("several", 5),
                ("several", 6),
                ("block", 7),
                ("tight_block", 8),
                ("tight_block", 9),
                ("lined_block", 10),
                ("doc_line", 11),
                ("doc_block", 12),
                ("beside_doc", 13),
                ("two_tags", 14),
                ("two_tags", 15),
                ("stray_closer", 17),
                ("between_prose", 18),
                ("crlf", 16),
            ]
        )
    );
}

#[trace("FR-004-AC-45")]
#[test]
fn tagged_cpp_tests_bind_the_listed_ids() {
    let google = "#include <gtest/gtest.h>\n\n\
        // trace: FR-001-AC-1\nTEST(Lamp, Lights) {}\n\n\
        /* trace: FR-001-AC-2, FR-001-AC-3 */\nTEST(Lamp, Dark) {}\n";
    let cpputest = "#include <CppUTest/TestHarness.h>\n\nTEST_GROUP(Door) {};\n\n\
        // trace: FR-001-AC-4\nTEST(Door, Opens) {}\n";
    assert_eq!(
        claims(
            "cpp-forms",
            &[
                ("tests/google.cpp", google),
                ("tests/cpputest.cpp", cpputest)
            ]
        ),
        expected(
            "cpp-trace-comment",
            &[
                ("Lamp.Lights", 1),
                ("Lamp.Dark", 2),
                ("Lamp.Dark", 3),
                ("Door.Opens", 4),
            ]
        )
    );
}

/// Comments that are no tag, in C and in C++.
const NEAR_MISSES: &[&str] = &[
    "// see trace: FR-001-AC-2",
    "// trace: FR-001-AC-3 covers the lamp",
    "// The trace: FR-001-AC-4 tag goes above a test.",
    "// trace FR-001-AC-5",
    "// traces: FR-001-AC-6",
    "// Trace: FR-001-AC-7",
    "// trace: FR-001-AC-8 FR-001-AC-9",
    "// trace: FR-001-AC-10,",
    "// trace: {ids}",
    "// trace: \"...\"",
    "// trace: \"FR-001-AC-11",
    "/* Lights the lamp.\n * trace: FR-001-AC-12\n */",
    "/* trace: FR-001-AC-13\n * and the door.\n */",
    "/* trace: FR-001-AC-14 */ /* and more */",
    "// trace: FR-001-AC-16\n\n",
    "// trace: FR-001-AC-20, \"FR-001-AC-21\"",
    "/* trace: \"FR-001-AC-22\", FR-001-AC-23 */",
    "// trace: FR-001-AC-24..FR-001-AC-26, \"FR-001-AC-27\"",
    "// trace: \"FR-001-AC-24..FR-001-AC-26\", FR-001-AC-27",
    "",
];

/// The near misses as `(name, definition)` pairs, each defined by `define`
/// from a name and a body, followed by one tagged control.
fn near_miss_tests(define: fn(&str, &str) -> String) -> Vec<(String, String)> {
    let mut tests: Vec<(String, String)> = NEAR_MISSES
        .iter()
        .enumerate()
        .map(|(n, comment)| {
            let name = format!("near_{n}");
            let definition = format!("{comment}\n{}", define(&name, ""));
            (name, definition)
        })
        .collect();
    let trailing = format!("{} // trace: FR-001-AC-17", define("trailing", ""));
    let inside = define("inside", "\n    // trace: FR-001-AC-18\n");
    let literal = define(
        "literal",
        "\n    const char *text = \"// trace: FR-001-AC-19\";\n",
    );
    let control = format!("// trace: FR-001-AC-1\n{}", define("control", ""));
    for (name, definition) in [
        ("trailing", trailing),
        ("inside", inside),
        ("literal", literal),
        ("control", control),
    ] {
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
fn near_misses_in_c_and_cpp_comments_bind_nothing() {
    let sources = both_languages(
        &near_miss_tests(c_definition),
        &near_miss_tests(cpp_definition),
    );
    let files: Vec<(&str, &str)> = sources
        .iter()
        .map(|(path, source)| (*path, source.as_str()))
        .collect();
    let mut wanted = expected("c-trace-comment", &[("control", 1)]);
    wanted.extend(expected("cpp-trace-comment", &[("Near.control", 1)]));
    wanted.sort();
    assert_eq!(claims("near-misses", &files), wanted);
}

#[trace("FR-004-AC-46")]
#[test]
fn a_range_in_a_c_or_cpp_tag_binds_nothing_and_is_reported() {
    let ranged = |define: fn(&str, &str) -> String| -> Vec<(String, String)> {
        [
            ("bare", "// trace: FR-001-AC-1..FR-001-AC-3"),
            ("quoted", "// trace: \"FR-001-AC-4..FR-001-AC-6\""),
        ]
        .map(|(name, comment)| (name.to_string(), format!("{comment}\n{}", define(name, ""))))
        .to_vec()
    };
    let sources = both_languages(&ranged(c_definition), &ranged(cpp_definition));
    let files: Vec<(&str, &str)> = sources
        .iter()
        .map(|(path, source)| (*path, source.as_str()))
        .collect();
    assert_eq!(claims("range-claims", &files), Vec::<String>::new());
    let report = run("range-report", &["coverage", "--json"], &files);
    let reported: Vec<String> = report["diagnostics"]
        .as_array()
        .expect("diagnostics")
        .iter()
        .filter(|d| d["reason"] == "range-in-trace-tag")
        .map(Value::to_string)
        .collect();
    for (path, _) in &files {
        for range in ["FR-001-AC-1..FR-001-AC-3", "FR-001-AC-4..FR-001-AC-6"] {
            assert!(
                reported
                    .iter()
                    .any(|d| d.contains(path) && d.contains(range)),
                "{path} {range}: {reported:?}"
            );
        }
    }
}

const C_CODE: &str = r#"#include "pump.h"

// implements: FR-001-AC-1
int pump_start(void) { return 0; }

/* implements: "FR-001-AC-2", "FR-001-AC-3" */
static int pump_stop(void) { return 0; }

/** Sets the speed. */
// implements: FR-001-AC-4,FR-001-AC-5
void
pump_speed(int speed)
{
    (void)speed;
}

// implements: FR-001
struct pump { int on; };

// implements: FR-001-AC-12
union pump_value { int raw; float bar; };

// implements: FR-001-AC-13
enum pump_state { PUMP_OFF, PUMP_ON };
"#;

const CPP_CODE: &str = "// implements: FR-001-AC-14
namespace plant {

// implements: FR-001-AC-6
class Pump {
 public:
  // implements: FR-001-AC-7
  void start() { on_ = true; }
  void stop();

 private:
  bool on_ = false;
};

}  // namespace plant

/* implements: FR-001-AC-8 */
void plant::Pump::stop() { on_ = false; }

// implements: FR-001-AC-9
int speed() { return 3; }

// implements: FR-001-AC-15
struct Flow { int litres; };

// implements: FR-001-AC-16
union Reading { int raw; float bar; };

// implements: FR-001-AC-17
enum class State { off, on };
";

/// A Unity and a GoogleTest file whose test is marked as code.
fn marked_tests() -> [(&'static str, String); 2] {
    let c = unity(&[(
        "marked_test",
        "// implements: FR-001-AC-2\nvoid marked_test(void) {}",
    )]);
    let cpp = "#include <gtest/gtest.h>\n\n\
        // implements: FR-001-AC-2\nTEST(Pump, Starts) {}\n";
    [("tests/marked.c", c), ("tests/marked.cpp", cpp.to_string())]
}

#[trace("FR-004-AC-48")]
#[test]
fn marked_c_and_cpp_code_implements_the_listed_ids() {
    let template = value(&form("c-implements-comment"), "template");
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
        "c-implements-comment",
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
    wanted.push("pump FR-001 c-implements-comment".to_string());
    wanted.extend(expected(
        "cpp-implements-comment",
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
    let mut claims = expected("c-implements-comment", rows);
    claims.extend(expected("cpp-implements-comment", rows));
    claims.sort();
    claims
}

/// Comments above a function that name an id and are no mark.
const NO_MARKS: &[&str] = &[
    "// FR-001-AC-2",
    "// Starts the pump, see FR-001-AC-2.",
    "// This function implements: FR-001-AC-2",
    "// implements: FR-001-AC-2 at start",
    "// implements FR-001-AC-2",
    "// Implements: FR-001-AC-2",
    "// trace: FR-001-AC-2",
    "// implements: FR-001-AC-2, \"FR-001-AC-3\"",
    "/* Starts the pump.\n * implements: FR-001-AC-2\n */",
    "// implements: FR-001-AC-2\n",
    "// implements: FR-001-AC-2\nint declared(int speed);",
];

#[trace("FR-004-AC-49")]
#[test]
fn an_ordinary_comment_marks_no_c_or_cpp_code() {
    let mut code = String::new();
    for (n, comment) in NO_MARKS.iter().enumerate() {
        code.push_str(&format!(
            "{comment}\nint near_{n}(void) {{ return 0; }}\n\n"
        ));
    }
    code.push_str(
        "int trailing(void) { return 0; } // implements: FR-001-AC-2\n\n\
         int inside(void) {\n    // implements: FR-001-AC-2\n    return 0;\n}\n\n\
         const char *literal(void) {\n    return \"// implements: FR-001-AC-2\";\n}\n\n\
         // implements: FR-001-AC-1\nint control(void) { return 0; }\n",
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
fn a_mark_line_between_lines_of_prose_marks_the_code() {
    let source = "// The old pump did not do this. It no longer\n\
        // implements: FR-001-AC-1\nint prose_before(void) { return 0; }\n\n\
        // implements: FR-001-AC-2\n// is left to the caller.\n\
        int prose_after(void) { return 0; }\n\n\
        // Starts the pump.\n// implements: FR-001-AC-3\n// Call it once.\n\
        int prose_around(void) { return 0; }\n";
    let files = [("src/prose.c", source), ("src/prose.cpp", source)];
    assert_eq!(
        relations("implements", "mark-in-prose", &files),
        in_both_forms(&[("prose_before", 1), ("prose_after", 2), ("prose_around", 3)])
    );
}

#[trace("FR-004-AC-51")]
#[test]
fn a_mark_needs_a_named_definition() {
    let source = "// implements: FR-001-AC-1\ntypedef struct { int on; } pump_t;\n\n\
        // implements: FR-001-AC-2\ntypedef union { int raw; float bar; } value_t;\n\n\
        // implements: FR-001-AC-3\ntypedef enum { OFF, ON } state_t;\n\n\
        // implements: FR-001-AC-4\ntypedef struct valve { int open; } valve_t;\n\n\
        // implements: FR-001-AC-5\ntypedef struct { int on; } *pump_ref;\n\n\
        // implements: FR-001-AC-6\ntypedef struct { int on; } pump_bank[4];\n";
    let cpp = format!("{source}\n// implements: FR-001-AC-7\nnamespace {{ int hidden; }}\n");
    let files = [("src/unnamed.c", source), ("src/unnamed.cpp", cpp.as_str())];
    assert_eq!(
        relations("implements", "unnamed", &files),
        in_both_forms(&[("pump_t", 1), ("value_t", 2), ("state_t", 3), ("valve", 4)])
    );
}

#[trace("FR-004-AC-49")]
#[test]
fn a_range_in_a_c_or_cpp_mark_binds_nothing_and_is_reported() {
    let source = "// implements: FR-001-AC-1..FR-001-AC-3\nint ranged(void) { return 0; }\n";
    let files = [("src/ranged.c", source), ("src/ranged.cpp", source)];
    assert_eq!(
        relations("implements", "marked-range", &files),
        Vec::<String>::new()
    );
    let report = run("marked-range-report", &["coverage", "--json"], &files);
    let reported: Vec<String> = report["diagnostics"]
        .as_array()
        .expect("diagnostics")
        .iter()
        .filter(|d| d["reason"] == "range-in-trace-tag")
        .map(Value::to_string)
        .collect();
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
