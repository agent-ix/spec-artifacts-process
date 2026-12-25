//! An `NFR` may state its requirement in a `Measurement and Evaluation` table
//! alone, so the absence of an `Acceptance Criteria` section is not a finding.

mod support;

use std::fs;
use std::process::Command;

use ix_trace_rs::trace;
use support::{module_args, quire, scratch};

#[test]
#[trace("FR-004-AC-67")]
fn nfr_without_acceptance_criteria_is_healthy() {
    let dir = scratch("nfr-measurement");
    fs::create_dir_all(dir.join("spec")).expect("spec dir");
    fs::write(
        dir.join("spec/NFR-001.md"),
        "---\nid: NFR-001\ntype: NFR\ntitle: Start time\nquality_attribute: performance\n---\n\n\
         ## Measurement and Evaluation\n\n\
         | Metric | Target | Threshold | Method |\n| --- | --- | --- | --- |\n\
         | Start time | 1 s | 2 s | Test |\n",
    )
    .expect("spec");

    let output = Command::new(quire())
        .arg("coverage")
        .args(module_args())
        .arg("--scope")
        .arg(&dir)
        .arg("--json")
        .output()
        .expect("run quire coverage");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stdout}\n{stderr}");
    // The NFR was read: its measurement row is an obligation.
    assert!(stdout.contains("NFR-001-M-1"), "{stdout}\n{stderr}");
    assert!(
        !format!("{stdout}{stderr}").contains("nfr-acceptance-criterion"),
        "the absent section was reported:\n{stdout}\n{stderr}"
    );
}
