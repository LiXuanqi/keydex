use std::{fs, path::Path, process::Command};

fn keydex(home: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_keydex"));
    command
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("custom"));
    command
}

#[test]
fn init_creates_buildable_shortcuts_and_preserves_edits() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let file = home.join("custom/keydex/shortcuts.toml");
    assert!(keydex(home).arg("init").output().unwrap().status.success());
    let catalog = home.join("out.json");
    let result = keydex(home)
        .args(["build", "--manual"])
        .arg(&file)
        .arg("-o")
        .arg(&catalog)
        .output()
        .unwrap();
    assert!(result.status.success(), "{:?}", result.stderr);
    assert!(
        fs::read_to_string(catalog)
            .unwrap()
            .contains("Reopen closed tab")
    );
    fs::write(&file, "my edits").unwrap();
    let result = keydex(home).arg("init").output().unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("shortcuts.toml"));
    assert_eq!(fs::read_to_string(file).unwrap(), "my edits");
}

#[test]
fn relative_config_home_uses_home_directory() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    assert!(
        keydex(home)
            .current_dir(home)
            .env("XDG_CONFIG_HOME", "relative")
            .arg("init")
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(home.join(".config/keydex/shortcuts.toml").is_file());
}

#[cfg(target_os = "macos")]
#[test]
fn show_explains_missing_config_and_respects_explicit_paths() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let output = keydex(home).arg("show").output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("keydex init"));
    let path = home.join("custom/keydex");
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("shortcuts.toml"), "broken").unwrap();
    let output = keydex(home).output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("shortcuts.toml"));
    let output = keydex(home)
        .arg("show")
        .arg(home.join("missing.json"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing.json"));
}
