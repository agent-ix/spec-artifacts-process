use spec_artifacts_process_assets::assets;

#[test]
fn module_assets_expose_stable_paths_and_source_bytes() {
    let files = assets();
    assert!(files.windows(2).all(|pair| pair[0].path < pair[1].path));

    let manifest = files
        .iter()
        .find(|asset| asset.path == "manifest.yaml")
        .expect("module manifest is embedded");
    assert!(
        std::str::from_utf8(manifest.bytes)
            .expect("manifest is UTF-8")
            .contains("name: spec-artifacts-process")
    );

    assert!(
        files
            .iter()
            .any(|asset| asset.path == "schemas/DossierDocument.json")
    );
    assert!(
        files
            .iter()
            .any(|asset| asset.path == "templates/DossierDocument.md")
    );
    assert!(files.iter().any(|asset| asset.path == "mappings.yaml"));
}
