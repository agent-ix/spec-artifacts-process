//! The shipped skeletons are valid documents of this module.
//!
//! - Every `skeletons/<Type>.md` is held byte for byte in the `example`
//!   member of the valid corpus, so the strict corpus run validates it with the
//!   documents it names.
//! - `skeletons/Standard.sysml.md` (the same declarations as one `sysml`
//!   fence) validates under `--strict` in place of its table form.

mod support;

use std::fs;

use support::{copy_tree, corpus_findings, fixtures, root, scratch, validate};

/// Where the `example` corpus member holds each table skeleton.
const SKELETONS: [(&str, &str); 19] = [
    ("ADR.md", "spec/design/ADR-001.md"),
    ("Anomaly.md", "spec/anomalies/AN-001.md"),
    ("DossierDocument.md", "spec/dossier/DOS-SRS.md"),
    ("FeatureRiskRating.md", "spec/ratings/FRR-001.md"),
    ("Feedback.md", "spec/feedback/FB-001.md"),
    ("Finding.md", "spec/findings/FIND-001.md"),
    ("Inspections.md", "spec/inspections.md"),
    ("IntendedUse.md", "spec/intended-use/IU-001.md"),
    ("Plan.md", "spec/plans/Plan-001.md"),
    ("Review.md", "spec/reviews/RV-001.md"),
    ("RoleSpec.md", "spec/roles/ROLE.md"),
    ("Rubric.md", "spec/rubrics/example-rubric.md"),
    (
        "SignedArtifactManifest.md",
        "spec/signed-artifact-manifests/SAM-001.md",
    ),
    ("SpecReview.md", "spec/reviews/SR-001.md"),
    ("Standard.md", "spec/standards/Standard-001.md"),
    ("SuiteRegistry.md", "spec/suites.md"),
    ("Task.md", "spec/tasks/Task-001.md"),
    ("TestMatrix.md", "spec/import/tests.md"),
    ("TestMatrixIndex.md", "spec/tests.md"),
];

fn shipped() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root().join("spec_artifacts_process/skeletons"))
        .expect("skeletons/")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// Implements: FR-012-AC-1.
#[test]
fn the_valid_corpus_holds_every_table_skeleton_unchanged() {
    let tables: Vec<String> = shipped()
        .into_iter()
        .filter(|name| !name.ends_with(".sysml.md"))
        .collect();
    let mut listed: Vec<String> = SKELETONS.iter().map(|(name, _)| name.to_string()).collect();
    listed.sort();
    assert_eq!(tables, listed, "a skeleton is missing from the corpus map");
    for (name, path) in SKELETONS {
        let skeleton =
            fs::read(root().join("spec_artifacts_process/skeletons").join(name)).expect("skeleton");
        let held = fs::read(fixtures().join("valid/example").join(path))
            .unwrap_or_else(|e| panic!("valid/example/{path}: {e}"));
        assert!(
            skeleton == held,
            "valid/example/{path} differs from skeletons/{name}"
        );
    }
}

/// Implements: FR-012-AC-1.
#[test]
fn the_sysml_standard_skeleton_validates_in_place_of_its_table_form() {
    let corpus = scratch("standard-sysml");
    copy_tree(&fixtures().join("valid"), &corpus);
    let (_, path) = SKELETONS
        .iter()
        .find(|(name, _)| *name == "Standard.md")
        .expect("Standard.md");
    fs::copy(
        root().join("spec_artifacts_process/skeletons/Standard.sysml.md"),
        corpus.join("example").join(path),
    )
    .expect("swap in the sysml skeleton");
    let findings = corpus_findings(&validate(&corpus).lines, &corpus);
    let _ = fs::remove_dir_all(&corpus);
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}
