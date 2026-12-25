//! Collects what decides whether a plugin and a server can call each other (`dynamic::build_id`).
//!
//! Rust has no stable layout or calling convention, so the compiler counts, and so do the
//! sources that define the shared types and traits.

use std::hash::Hasher;
use std::path::{Path, PathBuf};

/// FNV-1a: the same on every platform and with every compiler.
struct Fnv(u64);

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
}

fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=RUSTC");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let version = std::process::Command::new(rustc)
        .arg("--version")
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_default();
    println!("cargo:rustc-env=HS_PDK_RUSTC={version}");

    let mut hash = Fnv(0xcbf2_9ce4_8422_2325);
    for dir in ["src", "../hyperspace-core/src"] {
        println!("cargo:rerun-if-changed={dir}");
        let mut files = Vec::new();
        sources(Path::new(dir), &mut files);
        files.sort();
        for file in files {
            hash.write(&std::fs::read(file).unwrap_or_default());
        }
    }
    println!("cargo:rustc-env=HS_PDK_SOURCES={:016x}", hash.finish());
}
