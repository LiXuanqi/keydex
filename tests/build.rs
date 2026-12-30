use serde_json::Value;
use std::{
    fs,
    process::{Command, Output},
};

fn run(dir: &std::path::Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_keydex"))
        .current_dir(dir)
        .args(["build", "--output", "catalog.json"])
        .args(args)
        .output()
        .unwrap()
}

fn read(dir: &std::path::Path) -> Value {
    serde_json::from_slice(&fs::read(dir.join("catalog.json")).unwrap()).unwrap()
}

#[test]
fn examples_match_reference_and_warn_once() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    fs::write(
        d.join("personal.toml"),
        include_str!("../examples/personal.toml"),
    )
    .unwrap();
    fs::write(
        d.join("aero.toml"),
        include_str!("../examples/aerospace.toml"),
    )
    .unwrap();
    let output = run(
        d,
        &["--manual", "personal.toml", "--aerospace", "aero.toml"],
    );
    assert!(output.status.success(), "{output:?}");
    let expected: Value =
        serde_json::from_str(include_str!("../docs/catalog.example.json")).unwrap();
    assert_eq!(read(d), expected);
    assert_eq!(
        String::from_utf8_lossy(&output.stderr)
            .matches("possible conflict")
            .count(),
        1
    );
}

fn entry(app: &str, keys: &str, description: &str) -> String {
    format!("[[bindings]]\napp='{app}'\nkeys='{keys}'\ndescription='{description}'\n")
}

#[test]
fn order_and_repeated_inputs_do_not_change_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    fs::write(
        d.join("a.toml"),
        entry("Browser", "Shift+Command+T", " Reopen "),
    )
    .unwrap();
    fs::write(
        d.join("b.toml"),
        entry("browser", "cmd+shift+t", "Reopen") + &entry("editor", "Cmd+Shift+T", "New"),
    )
    .unwrap();
    let output = run(d, &["--manual", "b.toml", "--manual", "a.toml"]);
    assert!(output.status.success() && output.stderr.is_empty());
    let first = fs::read(d.join("catalog.json")).unwrap();
    assert_eq!(read(d)["bindings"].as_array().unwrap().len(), 2);
    assert_eq!(
        read(d)["bindings"][0]["sources"],
        serde_json::json!(["a", "b"])
    );
    assert!(
        run(
            d,
            &[
                "--manual", "a.toml", "--manual", "b.toml", "--manual", "a.toml"
            ]
        )
        .status
        .success()
    );
    assert_eq!(first, fs::read(d.join("catalog.json")).unwrap());
}

#[test]
fn invalid_inputs_preserve_previous_catalog() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    let output = d.join("catalog.json");
    fs::write(&output, "previous").unwrap();
    for keys in [
        "Ctrl+Ctrl+K",
        "Alt+Option+F",
        "cmd",
        "g g",
        "Ctrl++X",
        "X+Y",
        "",
    ] {
        fs::write(d.join("bad.toml"), entry("app", keys, "Action")).unwrap();
        assert!(
            !run(d, &["--manual", "bad.toml"]).status.success(),
            "{keys}"
        );
    }
    for args in [
        &[][..],
        &["--manual", "missing.toml"],
        &["--manual", "catalog.json"],
        &["--aerospace", "bad.toml"],
    ] {
        assert!(!run(d, args).status.success());
    }
    assert_eq!(fs::read_to_string(output).unwrap(), "previous");
}

#[test]
fn unsupported_commands_are_never_exported() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    fs::write(
        d.join("aero.toml"),
        r#"
[mode.main.binding]
ctrl-alt-b = ['workspace 3', 'exec-and-forget /usr/bin/open -a "Google Chrome"']
ctrl-alt-a = 'exec-and-forget echo PRIVATE_PAYLOAD'
ctrl-alt-g = 'move-node-to-workspace --focus-follows-window 4'
[mode.service.binding]
esc = 'mode main'
"#,
    )
    .unwrap();
    let output = run(d, &["--aerospace", "aero.toml"]);
    assert!(output.status.success());
    let warnings = String::from_utf8_lossy(&output.stderr);
    assert!(warnings.contains("ctrl-alt-a") && warnings.contains("service"));
    let doc = read(d);
    assert_eq!(doc["bindings"].as_array().unwrap().len(), 2);
    assert_eq!(
        doc["bindings"][0]["description"],
        "Open or focus Google Chrome on workspace 3"
    );
    assert!(!warnings.contains("PRIVATE_PAYLOAD") && !doc.to_string().contains("PRIVATE_PAYLOAD"));
}
