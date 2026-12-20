//! Process catalog, coverage and advice contract through the shipped commands.
//!
//! The README documents the isolated inputs for `make test-catalog-advice`.

mod support;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use support::{copy_tree, fixtures, module_args, quire, root, scratch};

const DIFFERENTIAL: &str = "differential-testing";
const DOWNSTREAM: &str = "downstream-consumer-revalidation";

fn module() -> PathBuf {
    root().join("spec_artifacts_process")
}

fn required_path(variable: &str) -> PathBuf {
    let path =
        PathBuf::from(env::var_os(variable).unwrap_or_else(|| panic!("{variable} is required")));
    assert!(path.is_absolute(), "{variable} must be an absolute path");
    path
}

fn run_json(command: &mut Command) -> Value {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{command:?}: {error}"));
    assert!(
        output.status.success(),
        "{command:?}: {}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr),
    );
    serde_json::from_slice(&output.stdout).expect("command emitted structured JSON")
}

struct QuoinFixture(PathBuf);

impl QuoinFixture {
    fn new(name: &str) -> Self {
        let root = scratch(name);
        for directory in ["home", "tmp", "ix"] {
            fs::create_dir(root.join(directory)).expect("private environment directory");
        }
        copy_tree(&required_path("QUOIN_CATALOG_HOME"), &root.join("ix"));
        copy_tree(&fixtures().join("catalog_advice"), &root.join("corpus"));
        Self(root)
    }

    fn command(&self) -> Command {
        let mut command = Command::new(required_path("QUOIN"));
        command
            .current_dir(&self.0)
            .env_clear()
            .env("HOME", self.0.join("home"))
            .env("TMPDIR", self.0.join("tmp"))
            .env("IX_HOME", self.0.join("ix"))
            .env("IX_CONFIG_ROOT", self.0.join("ix"));
        command
    }

    fn catalog(&self, module: &Path) -> BTreeMap<String, Value> {
        let result = run_json(
            self.command()
                .args(["catalog", "methods", "--no-project-config", "--json"])
                .env("QUOIN_MODULE_PATHS", module),
        );
        assert_eq!(result["duplicates"], json!([]));
        assert_eq!(result["unreadable"], json!([]));
        let methods = by_key(&result, "methods", "id");
        assert!(
            methods
                .values()
                .all(|entry| entry["moduleName"] == "spec-artifacts-process")
        );
        methods
    }

    fn advice(&self, module: &Path, case: &str) -> BTreeMap<String, Value> {
        let roots = self.0.join(case);
        // Coverage and property classification share these exact inputs.
        // The catalog reads the selected Process module directly.
        copy_tree(module, &roots.join("process"));
        copy_tree(
            &root().join("tools/node_modules/@agent-ix/spec-artifacts-iso"),
            &roots.join("iso"),
        );
        let result = run_json(
            self.command()
                .args(["advise", "--repo"])
                .arg(self.0.join("corpus"))
                .args(["--no-project-config", "--json"])
                .env("IX_FILAMENT_MODULES_PATH", &roots)
                .env("QUOIN_MODULE_PATHS", module),
        );
        by_key(&result, "advice", "obligation")
    }
}

impl Drop for QuoinFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn by_key(value: &Value, member: &str, key: &str) -> BTreeMap<String, Value> {
    let mut keyed = BTreeMap::new();
    for row in value[member].as_array().expect("expected rows") {
        let id = row[key].as_str().expect("row identifier");
        assert!(
            keyed.insert(id.to_owned(), row.clone()).is_none(),
            "duplicate {id}"
        );
    }
    keyed
}

#[trace("FR-007-AC-18", "FR-007-AC-19", "FR-007-AC-20")]
#[test]
#[ignore = "requires the isolated Quoin and packaged module inputs documented above"]
fn catalog_export_adds_exactly_the_two_methods_and_preserves_prior_entries() {
    let fixture = QuoinFixture::new("catalog-export");
    let baseline = fixture.catalog(&required_path("PROCESS_BASELINE_MODULE"));
    let packaged = fixture.catalog(&required_path("PROCESS_PACKAGED_MODULE"));
    let mut declared = fixture.catalog(&module());
    assert_eq!(baseline.len(), 33);
    assert_eq!(declared, packaged);
    assert_eq!(declared.len(), 35);
    for (id, class, kind, fact, tools) in [
        (
            DIFFERENTIAL,
            "Test",
            "Property",
            "cross-implementation-comparison",
            json!(["proptest", "cargo test"]),
        ),
        (
            DOWNSTREAM,
            "Demonstration",
            "Demonstration",
            "downstream-consumer-comparison",
            json!(["quire validate"]),
        ),
    ] {
        let entry = declared.remove(id).expect("newly declared method");
        assert_eq!(entry["class"], class);
        assert_eq!(entry["evidenceKind"], kind);
        assert_eq!(entry["applicability"], json!({ "characteristics": [fact] }));
        assert_eq!(entry["tooling"], tools);
    }
    assert_eq!(declared, baseline);
}

#[trace("FR-007-AC-18", "FR-007-AC-19")]
#[test]
#[ignore = "requires the isolated Quoin and baseline inputs documented above"]
fn advice_selects_both_methods_and_preserves_the_existing_recommendations() {
    let fixture = QuoinFixture::new("catalog-advice");
    let baseline = fixture.advice(&required_path("PROCESS_BASELINE_MODULE"), "baseline");
    let candidate = fixture.advice(&module(), "candidate");
    let catalog = fixture.catalog(&module());
    let selected = BTreeMap::from([
        ("FR-001-AC-1", DIFFERENTIAL),
        ("FR-001-AC-7", DOWNSTREAM),
        ("FR-001-AC-11", DOWNSTREAM),
        ("FR-001-AC-15", DIFFERENTIAL),
        ("FR-001-AC-16", DOWNSTREAM),
        ("FR-001-AC-17", DOWNSTREAM),
        ("NFR-001-AC-5", DOWNSTREAM),
    ]);
    assert_eq!(
        baseline.keys().collect::<Vec<_>>(),
        candidate.keys().collect::<Vec<_>>()
    );
    assert_eq!(candidate.len(), 19);
    for (id, row) in &candidate {
        let before = &baseline[id];
        let Some(method) = selected.get(id.as_str()) else {
            assert_eq!(row, before, "unrelated advice changed on {id}");
            continue;
        };
        let recommendations = row["recommended"].as_array().expect("recommended methods");
        let (new, previous): (Vec<_>, Vec<_>) = recommendations
            .iter()
            .partition(|entry| entry["method"] == DIFFERENTIAL || entry["method"] == DOWNSTREAM);
        assert_eq!(
            previous,
            before["recommended"]
                .as_array()
                .expect("prior methods")
                .iter()
                .collect::<Vec<_>>(),
            "prior recommendation order or reasons changed on {id}"
        );
        let [recommendation] = new.as_slice() else {
            panic!("{id}: {new:?}")
        };
        assert_eq!(recommendation["method"], *method);
        assert_eq!(row["authored"], before["authored"]);
        for flag in ["mismatch", "uncatalogued", "inconclusive"] {
            assert_eq!(row[flag], false, "{id}: {flag}");
        }
        let entry = &catalog[*method];
        for key in ["class", "evidenceKind", "applicability", "tooling"] {
            assert_eq!(recommendation[key], entry[key], "{id}: {key}");
        }
        assert_eq!(
            recommendation["reasons"],
            json!([{
                "rule": "characteristics", "value": entry["applicability"]["characteristics"][0]
            }])
        );
    }
    for (id, existing) in [
        ("FR-001-AC-2", "property-based-testing"),
        ("FR-001-AC-3", "metamorphic-testing"),
        ("FR-001-AC-4", "integration-testing"),
        ("FR-001-AC-5", "golden-approval-testing"),
    ] {
        assert!(
            candidate[id]["recommended"]
                .as_array()
                .expect("recommendations")
                .iter()
                .any(|entry| entry["method"] == existing),
            "{id} did not select {existing}"
        );
    }
    assert_eq!(candidate["NFR-001-AC-5"]["authored"], "Demonstration");
}

#[trace("FR-007-AC-20")]
#[test]
fn quire_coverage_recognizes_both_precise_method_ids() {
    let result = run_json(
        Command::new(quire())
            .args(["coverage", "--scope"])
            .arg(fixtures().join("catalog_advice"))
            .args(module_args())
            .arg("--json"),
    );
    let obligations = by_key(&result, "obligations", "id");
    assert_eq!(obligations["FR-001-AC-1"]["method"], DIFFERENTIAL);
    assert_eq!(obligations["FR-001-AC-11"]["method"], DOWNSTREAM);
    assert_eq!(obligations["FR-001-AC-12"]["method"], "differential-testng");
    let uncatalogued = result["diagnostics"]
        .as_array()
        .expect("coverage diagnostics")
        .iter()
        .filter(|finding| finding["reason"] == "uncatalogued-verification-method")
        .map(|finding| finding["value"].as_str().expect("authored method spelling"))
        .collect::<Vec<_>>();
    assert_eq!(uncatalogued, ["differential-testng"]);
}
