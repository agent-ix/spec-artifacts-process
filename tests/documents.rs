//! Validate single documents with Quire under `--strict`, outside any bundle.
//!
//! These are the archetype contracts a document meets on its own: table
//! columns, cell vocabularies and patterns, row ids and frontmatter fields.
//! Bundle rules (trace references, relations) are the corpus suite's.
//!
//! - Each `tests/fixtures/documents/valid/<name>.md` must pass with no finding.
//! - Each example document under `spec_artifacts_process/examples/` passes too.
//! - Each `tests/fixtures/documents/invalid/<case>/` holds one document that
//!   must fail with every diagnostic named in `expected-diagnostic.txt` (one
//!   per line) reported against it.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::trace;
use jsonschema::Registry;
use serde_json::{Value, json};
use support::{fixtures, module_args, quire, root};

fn documents(kind: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(fixtures().join("documents").join(kind))
        .unwrap_or_else(|e| panic!("documents/{kind}: {e}"))
        .map(|entry| entry.expect("entry").path())
        .collect();
    paths.sort();
    paths
}

/// `(success, findings naming the document)` of a strict single-document run.
fn validate(document: &Path) -> (bool, Vec<String>) {
    let output = Command::new(quire())
        .args(["validate", "--strict"])
        .args(module_args())
        .arg(document)
        .output()
        .unwrap_or_else(|e| panic!("{}: {e}; run `make modules`", quire().display()));
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let name = document.display().to_string();
    let findings = text
        .lines()
        .filter(|line| line.contains(&name))
        .map(str::to_string)
        .collect();
    (output.status.success(), findings)
}

#[trace("FR-018-AC-29", "FR-018-AC-30", "FR-018-AC-32", "FR-018-AC-33")]
#[test]
fn each_valid_document_passes_strict_validation() {
    let mut failures = Vec::new();
    for path in documents("valid") {
        let (success, findings) = validate(&path);
        if !success || !findings.is_empty() {
            failures.push(format!("{}:\n  {}", path.display(), findings.join("\n  ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn each_example_document_passes_strict_validation() {
    let mut examples: Vec<PathBuf> = fs::read_dir(root().join("spec_artifacts_process/examples"))
        .expect("examples/")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "md"))
        .collect();
    examples.sort();
    assert!(!examples.is_empty());
    for path in examples {
        let (success, findings) = validate(&path);
        assert!(
            success && findings.is_empty(),
            "{}:\n  {}",
            path.display(),
            findings.join("\n  ")
        );
    }
}

#[test]
fn each_invalid_document_raises_its_diagnostic() {
    let mut failures = Vec::new();
    for case in documents("invalid") {
        let name = case
            .file_name()
            .expect("case name")
            .to_string_lossy()
            .into_owned();
        let expected: Vec<String> = fs::read_to_string(case.join("expected-diagnostic.txt"))
            .unwrap_or_else(|e| panic!("documents/invalid/{name}/expected-diagnostic.txt: {e}"))
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        let document = case.join(format!("{name}.md"));
        let (success, findings) = validate(&document);
        let missing: Vec<&String> = expected
            .iter()
            .filter(|want| !findings.iter().any(|line| line.contains(want.as_str())))
            .collect();
        if success || !missing.is_empty() {
            failures.push(format!(
                "documents/invalid/{name}: expected {missing:?} (exit ok: {success})\n  {}",
                findings.join("\n  ")
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[trace(
    "FR-018-AC-24",
    "FR-018-AC-25",
    "FR-018-AC-26",
    "FR-018-AC-27",
    "FR-018-AC-28",
    "FR-018-AC-29",
    "FR-018-AC-30",
    "FR-018-AC-32",
    "FR-018-AC-33"
)]
#[test]
fn emitted_record_schema_accepts_each_new_dossier_kind() {
    let schemas = root().join("spec_artifacts_process/schemas");
    let model = read_json(&schemas.join("DossierDocument.json"));
    let core = root().join(
        "spec_artifacts_process/semantic/node_modules/@agent-ix/semantic-core/generated/json-schema",
    );
    let registry = Registry::new()
        .extend(schema_resources(&schemas).chain(schema_resources(&core)))
        .expect("register emitted schemas")
        .prepare()
        .expect("prepare emitted schemas");
    let validator = jsonschema::options()
        .offline()
        .with_registry(&registry)
        .build(&model)
        .expect("build offline DossierDocument validator");
    let mut record = read_json(&schemas.join("../examples/DossierDocument.record.json"));

    for kind in [
        "submission-package",
        "security-controls",
        "approval-trail",
        "incidents",
        "change-report",
        "lifecycle-practices",
        "development-plan",
        "configuration-management-plan",
        "design-reviews",
        "design-history-file",
        "cybersecurity-risk-assessment",
        "exposure-report",
        "transformation-report",
        "control-period",
    ] {
        record["documentKind"] = json!(kind);
        validator
            .validate(&record)
            .unwrap_or_else(|error| panic!("DossierDocument with {kind}: {error}"));
    }

    let expected_suffix = [
        "change-report",
        "lifecycle-practices",
        "development-plan",
        "configuration-management-plan",
        "design-reviews",
        "design-history-file",
    ];
    let record_kinds = read_json(&schemas.join("DossierKind.json"));
    let record_enum = record_kinds["enum"].as_array().expect("DossierKind enum");
    let frontmatter = read_json(&schemas.join("dossier-document-frontmatter.schema.json"));
    let frontmatter_enum = frontmatter["properties"]["document_kind"]["enum"]
        .as_array()
        .expect("frontmatter document_kind enum");
    for kinds in [record_enum, frontmatter_enum] {
        let suffix: Vec<&str> = kinds[kinds.len() - expected_suffix.len()..]
            .iter()
            .map(|value| value.as_str().expect("kind string"))
            .collect();
        assert_eq!(suffix, expected_suffix);
    }

    for (fixture, kind) in [
        ("dossier-kind-lifecycle-practices.md", "lifecycle-practices"),
        ("dossier-kind-development-plan.md", "development-plan"),
        (
            "dossier-kind-configuration-management-plan.md",
            "configuration-management-plan",
        ),
        ("dossier-kind-design-reviews.md", "design-reviews"),
        ("dossier-kind-design-history-file.md", "design-history-file"),
    ] {
        let path = fixtures().join("documents/valid").join(fixture);
        let document =
            fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert!(
            document
                .lines()
                .any(|line| line == format!("document_kind: {kind}")),
            "fixture {} must declare its exact kind {kind}",
            path.display()
        );
    }
}

fn read_json(path: &Path) -> Value {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn schema_resources(directory: &Path) -> impl Iterator<Item = (String, Value)> + '_ {
    fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("{}: {error}", directory.display()))
        .map(|entry| entry.expect("schema entry").path())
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
