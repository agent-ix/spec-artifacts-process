//! Test the authored concern with Quire and the typed record with JSON Schema.

mod support;

use std::collections::BTreeSet;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{fixtures, module_args, quire, root, scratch};

const MATRIX: &str = "---\nid: TM-001\ntitle: Example matrix\ntype: TestMatrix\n---\n\
    # TM-001: Example matrix\n\n## Test Case Summary\n\n";
const WITH_CONCERN: &str = "| Test ID | Title | Type | Traces To | Concern |\n\
    | --- | --- | --- | --- | --- |\n";
const WITHOUT_CONCERN: &str = "| Test ID | Title | Type | Traces To |\n\
    | --- | --- | --- | --- |\n";

fn quire_command(args: &[&str]) -> Command {
    let mut command = Command::new(quire());
    command.args(args).args(module_args());
    command
}

fn successful(output: &Output) {
    assert!(
        output.status.success(),
        "Quire returned {}:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr),
    );
}

fn read_json(path: &Path) -> Value {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn iso_concerns() -> BTreeSet<String> {
    let modules = env::var_os("MODULES_DIR")
        .map_or_else(|| root().join("tools/node_modules/@agent-ix"), Into::into);
    let published =
        read_json(&modules.join("spec-artifacts-iso/schemas/nfr-frontmatter.schema.json"));
    string_set(&published["properties"]["quality_attribute"]["enum"])
}

fn string_set(values: &Value) -> BTreeSet<String> {
    let values = values.as_array().expect("array of vocabulary tokens");
    let set: BTreeSet<_> = values
        .iter()
        .map(|value| value.as_str().expect("vocabulary token").to_owned())
        .collect();
    assert_eq!(set.len(), values.len(), "vocabulary tokens are unique");
    set
}

#[trace("FR-003-AC-18", "FR-003-AC-19")]
#[test]
fn concern_is_optional_and_extracted_on_its_own_row() {
    let dir = scratch("matrix-concern-cells");
    let document = dir.join("tests.md");
    let old_matrix = fixtures().join("documents/valid/testmatrix-status-column-omitted.md");
    let old_validation = quire_command(&["validate", "--strict"])
        .arg(old_matrix)
        .output()
        .expect("validate existing TestMatrix");
    successful(&old_validation);

    let mut markdown = format!("{MATRIX}{WITH_CONCERN}");
    let mut expected = Vec::new();
    for (index, concern) in iso_concerns()
        .into_iter()
        .chain([String::new()])
        .enumerate()
    {
        let test_id = format!("TC-{:03}", index + 1);
        writeln!(
            markdown,
            "| {test_id} | Example test | Integration | FR-001-AC-1 | {concern} |"
        )
        .expect("format row");
        expected.push(format!(
            "{test_id}\tExample test\tIntegration\tFR-001-AC-1\t{concern}"
        ));
    }
    fs::write(&document, markdown).expect("write mixed matrix");
    let validation = quire_command(&["validate", "--strict"])
        .arg(&document)
        .output()
        .expect("validate mixed TestMatrix");
    successful(&validation);
    let extraction = quire_command(&["extract"])
        .arg(&document)
        .output()
        .expect("extract mixed TestMatrix");
    successful(&extraction);
    let extracted: Value = serde_json::from_slice(&extraction.stdout).expect("extracted rows");
    assert_eq!(
        extracted["extraction"]["records"][0]["test_cases"],
        json!(expected)
    );

    fs::write(
        &document,
        format!("{MATRIX}{WITHOUT_CONCERN}| TC-001 | Example test | Integration | FR-001-AC-1 |\n"),
    )
    .expect("write matrix without optional columns");
    let omitted = quire_command(&["extract"])
        .arg(&document)
        .output()
        .expect("extract TestMatrix without Concern");
    let _ = fs::remove_dir_all(dir);
    successful(&omitted);
    let extracted: Value = serde_json::from_slice(&omitted.stdout).expect("extracted row");
    assert_eq!(
        extracted["extraction"]["records"][0]["test_cases"],
        json!(["TC-001\tExample test\tIntegration\tFR-001-AC-1"]),
    );
}

#[trace("FR-003-AC-18")]
#[test]
fn concern_refusals_identify_the_cell_without_relaxing_type() {
    let dir = scratch("matrix-concern-refusals");
    let document = dir.join("tests.md");
    let mut markdown = format!("{MATRIX}{WITH_CONCERN}");
    let values = ["other", "Security", "security, safety", "-", "UI Component"];
    for (index, value) in values.iter().enumerate() {
        writeln!(
            markdown,
            "| TC-{:03} | Concerns case | Integration | FR-001-AC-1 | {value} |",
            index + 1
        )
        .expect("format concern case");
    }
    markdown.push_str("| TC-006 | Wrong mechanism | Security | FR-001-AC-1 | security |\n");
    fs::write(&document, markdown).expect("write refusal cases");
    let refused = quire_command(&["--diagnostics-format", "json", "validate", "--strict"])
        .arg(&document)
        .output()
        .expect("validate refusal cases");
    let _ = fs::remove_dir_all(dir);
    let diagnostics = String::from_utf8(refused.stderr).expect("UTF-8 diagnostics");
    assert_eq!(refused.status.code(), Some(3), "{diagnostics}");
    let findings: Vec<Value> = diagnostics
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("JSON diagnostic"))
        .filter(|diagnostic| diagnostic["kind"] == "ValidationError")
        .collect();
    assert_eq!(findings.len(), values.len() + 1, "{diagnostics}");

    let mut expected_choices = iso_concerns();
    expected_choices.insert(String::new());
    for (index, value) in values.iter().enumerate() {
        let subject = format!("TC-{:03}: column 'Concern' cell '{value}'", index + 1);
        let message = assertion_message(&findings, &subject);
        let choices = message
            .split_once(" is not one of ")
            .and_then(|(_, suffix)| suffix.strip_suffix(" [assert]"))
            .expect("Quire reports the allowed values");
        let choices = serde_json::from_str(choices).expect("reported vocabulary");
        assert_eq!(string_set(&choices), expected_choices);
    }
    assertion_message(&findings, "TC-006: column 'Type' cell 'Security'");
}

fn assertion_message<'a>(findings: &'a [Value], subject: &str) -> &'a str {
    findings
        .iter()
        .filter(|finding| finding["reason"] == "assert")
        .filter_map(|finding| finding["message"].as_str())
        .find(|message| message.contains(subject))
        .unwrap_or_else(|| panic!("missing assertion for {subject}: {findings:?}"))
}

#[trace("FR-003-AC-19")]
#[test]
fn an_authored_concern_preserves_criterion_binding() {
    let dir = scratch("matrix-concern-binding");
    fs::create_dir(dir.join("spec")).expect("spec fixture directory");
    fs::create_dir(dir.join("tests")).expect("Rust test fixture directory");
    fs::write(
        dir.join("spec/FR-001-example.md"),
        "---\nid: FR-001\ntitle: Example\ntype: FR\n---\n# FR-001: Example\n\n\
         ## Acceptance Criteria\n\n| ID | Criteria | Verification |\n| --- | --- | --- |\n\
         | FR-001-AC-1 | Example criterion | Test |\n",
    )
    .expect("write requirement");
    fs::write(
        dir.join("tests/example.rs"),
        "#[trace(\"TC-001\", \"FR-001-AC-1\")]\n#[test]\nfn example_test() {}\n",
    )
    .expect("write tagged Rust evidence");
    let document = dir.join("spec/tests.md");
    fs::write(
        &document,
        format!("{MATRIX}{WITHOUT_CONCERN}| TC-001 | Example test | Unit | FR-001-AC-1 |\n"),
    )
    .expect("write matrix before adding concern");
    let before = coverage_matrix(&dir);
    fs::write(
        &document,
        format!(
            "{MATRIX}{WITH_CONCERN}| TC-001 | Example test | Unit | FR-001-AC-1 | security |\n"
        ),
    )
    .expect("write matrix with concern");
    let after = coverage_matrix(&dir);
    let _ = fs::remove_dir_all(dir);
    assert_eq!(after, before);
    let rendered = after.to_string();
    assert!(rendered.contains("\"id\":\"FR-001-AC-1\""));
    assert!(rendered.contains("\"status\":\"tagged\""));
    assert!(rendered.contains("\"qualified_name\":\"example_test\""));
}

fn coverage_matrix(scope: &Path) -> Value {
    let output = quire_command(&["matrix", "--format", "json"])
        .arg("--scope")
        .arg(scope)
        .output()
        .expect("compute criterion coverage");
    successful(&output);
    let report: Value = serde_json::from_slice(&output.stdout).expect("JSON coverage matrix");
    report["coverage_matrix"].clone()
}

#[trace("FR-003-AC-20")]
#[test]
fn emitted_record_schema_requires_an_iso_token_only_when_concern_is_authored() {
    let module = root().join("spec_artifacts_process");
    let schemas = module.join("schemas");
    let model = read_json(&schemas.join("TestMatrix.json"));
    let concern = read_json(&schemas.join("TestConcern.json"));
    assert_eq!(string_set(&concern["enum"]), iso_concerns());

    let core = module.join("semantic/node_modules/@agent-ix/semantic-core/generated/json-schema");
    let registry = jsonschema::Registry::new()
        .extend(schema_resources(&schemas).chain(schema_resources(&core)))
        .expect("register module and semantic-core schemas")
        .prepare()
        .expect("prepare local schemas");
    let validator = jsonschema::options()
        .offline()
        .with_registry(&registry)
        .build(&model)
        .expect("build offline TestMatrix validator");

    let mut record = read_json(&module.join("examples/TestMatrix.record.json"));
    let row = &record["testCases"][2];
    assert_eq!(row["concern"], "performance_efficiency");
    assert_eq!(row["type"], "Benchmark");
    validator
        .validate(&record)
        .expect("valid Concern-bearing record");
    record["testCases"][2]
        .as_object_mut()
        .expect("test case row")
        .remove("concern");
    validator
        .validate(&record)
        .expect("valid record without Concern");
    for invalid in [
        json!(""),
        json!("Security"),
        json!("ui"),
        json!(["security"]),
        Value::Null,
    ] {
        record["testCases"][2]["concern"] = invalid;
        let error = validator
            .validate(&record)
            .expect_err("invalid typed concern");
        assert_eq!(error.instance_path().to_string(), "/testCases/2/concern");
    }
}

fn schema_resources(directory: &Path) -> impl Iterator<Item = (String, Value)> {
    fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("{}: {error}; run `make install`", directory.display()))
        .map(|file| file.expect("schema entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .filter_map(|path| {
            let schema = read_json(&path);
            let id = schema["$id"].as_str()?.to_owned();
            Some((id, schema))
        })
}
