use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let crate_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let module_dir = crate_dir.join("../../spec_artifacts_process");
    let mut paths = vec![
        PathBuf::from("manifest.yaml"),
        PathBuf::from("mappings.yaml"),
    ];
    for directory in ["schemas", "templates"] {
        let asset_directory = module_dir.join(directory);
        println!("cargo:rerun-if-changed={}", asset_directory.display());
        collect_files(&asset_directory, &module_dir, &mut paths);
    }
    paths.sort();
    paths.dedup();

    let mut generated = String::from("pub static ASSETS: &[Asset] = &[\n");
    for path in &paths {
        let relative = path.to_string_lossy().replace('\\', "/");
        generated.push_str(&format!(
            "    Asset {{ path: {relative:?}, bytes: include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../spec_artifacts_process/{relative}\")) }},\n"
        ));
        println!("cargo:rerun-if-changed={}", module_dir.join(path).display());
    }
    generated.push_str("];\n");

    let output = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("assets.rs");
    fs::write(output, generated).expect("write generated asset table");
}

fn collect_files(directory: &Path, root: &Path, paths: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(directory).expect("read module asset directory");
    for entry in entries {
        let path = entry.expect("read module asset entry").path();
        if path.is_dir() {
            collect_files(&path, root, paths);
        } else if path.is_file() {
            paths.push(
                path.strip_prefix(root)
                    .expect("asset under module root")
                    .to_owned(),
            );
        }
    }
}
