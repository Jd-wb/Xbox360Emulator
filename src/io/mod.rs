//! # IO Emulation
//!
//! File system and input emulation for Xbox 360

use std::path::{Path, PathBuf};

/// Minimal content path resolver for HLE
pub struct ContentResolver {
    root: PathBuf,
}

impl ContentResolver {
    pub fn new<P: AsRef<Path>>(root: P) -> Self {
        Self { root: root.as_ref().to_path_buf() }
    }

    /// Map a title-relative content path to host
    pub fn resolve(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }
} 