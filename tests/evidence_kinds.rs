//! FR-029: the shared list of evidence kinds.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ix_trace_rs::trace;
use serde_yaml_ng::Value;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn manifest() -> Value {
    serde_yaml_ng::from_str(&read("spec_artifacts_process/manifest.yaml")).unwrap()
}

/// The kinds of the manifest, with their facts.
fn declared(manifest: &Value) -> BTreeMap<String, BTreeSet<String>> {
    let kinds = manifest["evidence_kinds"].as_mapping().unwrap();
    kinds
        .iter()
        .map(|(kind, entry)| {
            let kind = kind.as_str().unwrap();
            let says = |text: &Value| !text.as_str().unwrap().trim().is_empty();
            assert!(says(&entry["description"]), "{kind}");
            let facts = entry["facts"].as_mapping().unwrap().iter();
            let facts = facts.map(|(fact, text)| {
                let fact = fact.as_str().unwrap();
                assert!(says(text), "{kind}.{fact}");
                fact.to_owned()
            });
            (kind.to_owned(), facts.collect())
        })
        .collect()
}

#[trace("FR-029-AC-1")]
#[test]
fn the_manifest_declares_the_kinds_of_the_requirement() {
    let text = read("spec/functional/FR-029-evidence-kinds.md");
    let rows = text.lines().filter(|line| line.starts_with("| `"));
    let table: BTreeMap<String, BTreeSet<String>> = rows
        .map(|row| {
            let mut names = row.split('`').skip(1).step_by(2).map(str::to_owned);
            (names.next().unwrap(), names.collect())
        })
        .collect();
    assert_eq!(table.len(), 7);
    assert_eq!(declared(&manifest()), table);
}

#[trace("FR-029-AC-2")]
#[test]
fn no_kind_has_the_name_of_a_record_type() {
    let manifest = manifest();
    let types: BTreeSet<&str> = ["artifact_types", "object_types"]
        .iter()
        .flat_map(|section| manifest[*section].as_sequence().unwrap())
        .map(|entry| entry["name"].as_str().unwrap())
        .collect();
    for kind in declared(&manifest).keys() {
        assert!(!types.contains(kind.as_str()), "{kind}");
    }
}
