
use semver::Version;
use std::process::Command;

fn main() {
    let pr_manifest = std::fs::read_to_string("Cargo.toml")
        .expect("Failed to read Cargo.toml");

    let main_manifest = String::from_utf8(
        Command::new("git")
            .args(["show", "origin/main:Cargo.toml"])
            .output()
            .expect("Failed to execute git")
            .stdout,
    )
    .expect("Invalid UTF-8");

    let pr: toml::Value =
        toml::from_str(&pr_manifest).expect("Invalid PR Cargo.toml");

    let main: toml::Value =
        toml::from_str(&main_manifest).expect("Invalid main Cargo.toml");

    let pr_version = Version::parse(
        pr["workspace"]["package"]["version"]
            .as_str()
            .expect("Missing workspace.package.version"),
    )
    .expect("Invalid PR SemVer");

    let main_version = Version::parse(
        main["workspace"]["package"]["version"]
            .as_str()
            .expect("Missing main workspace.package.version"),
    )
    .expect("Invalid main SemVer");

    println!("Main branch version: {main_version}");
    println!("PR branch version:   {pr_version}");

    let changed = Command::new("git")
        .args(["diff", "HEAD~1", "HEAD", "--name-only"])
        .output()
        .expect("Failed to execute git");

    let changed_files = String::from_utf8_lossy(&changed.stdout);

    if !changed_files.lines().any(|f| f == "Cargo.toml") {
        panic!("ERROR: HEADでCargo.tomlが変更されていません。");
    }

    if pr_version > main_version {
        println!(
            "[OK] バージョンが正しく繰り上げられています \
             ({main_version} -> {pr_version})"
        );
    } else {
        panic!(
            "[NG] PRのバージョン ({pr_version}) は \
             main ({main_version}) より大きく指定してください。"
        );
    }
}
