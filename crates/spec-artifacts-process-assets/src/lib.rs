//! Compile-time access to the module assets consumed by Quire and Dossier.
//!
//! Paths are relative to the `spec_artifacts_process` module root. The bytes
//! are embedded directly from this repository's module source tree.

/// One asset from the `spec_artifacts_process` module.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Asset {
    /// Path relative to the module root, using `/` separators.
    pub path: &'static str,
    /// Exact source bytes of the asset.
    pub bytes: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

/// Return all embedded module assets in stable path order.
pub fn assets() -> &'static [Asset] {
    ASSETS
}
