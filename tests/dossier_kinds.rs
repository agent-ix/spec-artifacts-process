//! Every place that lists the `DossierDocument` kinds lists every kind the
//! document generator writes (FR-018).

mod support;

use std::fs;

use ix_trace_rs::trace;
use serde_json::Value;
use support::root;

/// Every `document_kind` the document generator writes. A kind the generator
/// gains is added here first; the test then names each place that lacks it.
const WRITTEN_KINDS: [&str; 31] = [
    "srs",
    "architecture",
    "trace-matrix",
    "rmm",
    "verification-report",
    "soup",
    "anomalies",
    "risk-management",
    "risk-management-plan",
    "release-record",
    "threat-model",
    "software-description",
    "documentation-level-decision",
    "software-design-specification",
    "device-description",
    "records-of-processing",
    "cybersecurity-risk-assessment",
    "vulnerability-management-plan",
    "security-controls",
    "approval-trail",
    "incidents",
    "exposure-report",
    "lifecycle-practices",
    "development-plan",
    "configuration-management-plan",
    "design-reviews",
    "design-history-file",
    "change-report",
    "submission-package",
    "transformation-report",
    "control-period",
];

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The text between the first `start` and the next `end`.
fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    text.split_once(start)
        .and_then(|(_, rest)| rest.split_once(end))
        .unwrap_or_else(|| panic!("no text between {start:?} and {end:?}"))
        .0
}

fn json_enum(path: &str, pointer: &str) -> Vec<String> {
    let value: Value =
        serde_json::from_str(&read(path)).unwrap_or_else(|error| panic!("{path}: {error}"));
    value
        .pointer(pointer)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("{path}: no array at {pointer}"))
        .iter()
        .map(|kind| kind.as_str().expect("kind string").to_owned())
        .collect()
}

#[trace("FR-018-AC-31")]
#[test]
fn every_written_kind_is_listed_in_every_place() {
    let package = "spec_artifacts_process";
    let frontmatter = format!("{package}/schemas/dossier-document-frontmatter.schema.json");
    let record = format!("{package}/schemas/DossierKind.json");
    let typespec = format!("{package}/semantic/main.tsp");
    let skeleton = format!("{package}/skeletons/DossierDocument.md");
    let requirement = "spec/functional/FR-018-dossier-document-archetype.md";

    let typespec_kinds = between(&read(&typespec), "enum DossierKind {", "}")
        .split(',')
        .map(|member| member.trim().trim_matches('`').to_owned())
        .collect();
    let skeleton_kinds = between(&read(&skeleton), "`document_kind` is ", ";")
        .split('|')
        .map(|member| member.trim().to_owned())
        .collect();
    // The list is the backticked words of one sentence.
    let requirement_kinds = between(
        &read(requirement),
        "frontmatter schema SHALL accept only `srs`",
        " for `document_kind`",
    )
    .split('`')
    .map(str::to_owned)
    .chain(["srs".to_owned()])
    .collect();

    let places: [(&str, Vec<String>); 5] = [
        (
            &frontmatter,
            json_enum(&frontmatter, "/properties/document_kind/enum"),
        ),
        (&record, json_enum(&record, "/enum")),
        (&typespec, typespec_kinds),
        (&skeleton, skeleton_kinds),
        (requirement, requirement_kinds),
    ];
    let missing: Vec<String> = places
        .iter()
        .flat_map(|(place, listed)| {
            WRITTEN_KINDS
                .iter()
                .filter(|kind| !listed.iter().any(|listed| listed == *kind))
                .map(move |kind| format!("{place} lacks `{kind}`"))
        })
        .collect();
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}
