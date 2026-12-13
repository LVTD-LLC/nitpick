fn main() {
    cli_source();
    indexnow_revision();
    println!("cargo:rerun-if-changed=content/blog");
    println!("cargo:rerun-if-changed=content/docs");
}

// Source identity for automatic IndexNow notifications, including non-Docker builds.
fn indexnow_revision() {
    use std::hash::{Hash, Hasher};
    fn visit(path: &std::path::Path, hash: &mut std::collections::hash_map::DefaultHasher) {
        let mut entries: Vec<_> = std::fs::read_dir(path).expect("app sources").map(|e| e.unwrap().path()).collect();
        entries.sort();
        for entry in entries {
            entry.hash(hash);
            if entry.is_dir() {
                visit(&entry, hash);
            } else {
                std::fs::read(entry).expect("source file").hash(hash);
            }
        }
    }
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    for path in ["src", "assets", "content"] {
        println!("cargo:rerun-if-changed={path}");
        visit(std::path::Path::new(path), &mut hash);
    }
    let mut features: Vec<_> = std::env::vars().filter(|(k, _)| k.starts_with("CARGO_FEATURE_")).collect();
    features.sort();
    features.hash(&mut hash);
    println!("cargo:rerun-if-env-changed=BUILD_REVISION");
    std::env::var("BUILD_REVISION").unwrap_or_default().hash(&mut hash);
    println!("cargo:rustc-env=INDEXNOW_REVISION={:016x}", hash.finish());
}

// This archive is public. Do not glob the private workspace or package build output.
fn cli_source() {
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("nitpick-cli.tar.gz");
    let files = [
        "Cargo.toml",
        "Cargo.lock",
        "README.md",
        "LICENSE",
        "src/main.rs",
        "src/hosted.rs",
        "src/runner.rs",
        "src/runner/pi.rs",
        "src/runner/engine.rs",
        "src/runner/evidence.rs",
        "src/runner/reference.rs",
    ];
    for file in files {
        let path = std::path::Path::new("cli").join(file);
        assert!(path.symlink_metadata().unwrap().is_file());
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let status = std::process::Command::new("tar")
        .current_dir("cli")
        .arg("-czf")
        .arg(output)
        .args(files)
        .status()
        .expect("tar is required to package the public CLI");
    assert!(status.success(), "CLI packaging failed");
}
