use std::path::Path;
use std::process::Command;

fn repo_file(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("cannot read {path}: {error}"))
}

#[test]
fn package_plugin_contract_and_binary_versions_are_0_3_1() {
    assert!(repo_file("Cargo.toml").contains("version = \"0.3.1\""));
    assert!(repo_file("herdr-plugin.toml").contains("version = \"0.3.1\""));
    let cargo_lock = repo_file("Cargo.lock").replace("\r\n", "\n");
    assert!(cargo_lock.contains("name = \"dagr\"\nversion = \"0.3.1\""));
    assert!(repo_file("CONTRACT.md").starts_with("# The dagr run-state contract — v3"));

    let output = Command::new(env!("CARGO_BIN_EXE_dagr"))
        .arg("--version")
        .output()
        .expect("dagr runs");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "dagr 0.3.1 (contract v3; reads v1/v2)"
    );
}

#[test]
fn installers_build_from_source_and_never_download() {
    for path in ["scripts/install.sh", "scripts/install.ps1"] {
        let installer = repo_file(path);
        assert!(installer.contains("build."), "{path} must delegate to the source build");
        for banned in ["http", "curl", "wget", "Invoke-WebRequest", "releases"] {
            assert!(!installer.contains(banned), "{path} must not download ({banned})");
        }
    }
}
