use crate::catalog::{Binding, Entry, Scope};
use toml::Value;

pub fn parse(text: &str) -> Result<Vec<Binding>, String> {
    let config: toml::Table = toml::from_str(text).map_err(|_| "invalid AeroSpace TOML")?;
    let modes = config
        .get("mode")
        .and_then(Value::as_table)
        .ok_or("missing mode table")?;
    for mode in modes.keys().filter(|m| *m != "main") {
        eprintln!("warning: skipped unsupported AeroSpace mode {mode}");
    }
    let bindings = modes
        .get("main")
        .and_then(|m| m.get("binding"))
        .and_then(Value::as_table)
        .ok_or("missing mode.main.binding table")?;
    let mut result = Vec::new();
    for (key, value) in bindings {
        let commands = match value {
            Value::String(cmd) => vec![cmd.as_str()],
            Value::Array(items) => items
                .iter()
                .map(Value::as_str)
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| format!("invalid command list for {key}"))?,
            _ => return Err(format!("invalid binding for {key}")),
        };
        if commands.is_empty() || commands.iter().any(|s| s.trim().is_empty()) {
            return Err(format!("empty command for {key}"));
        }
        let Some(description) = describe(&commands) else {
            eprintln!("warning: skipped unsupported AeroSpace command for {key}");
            continue;
        };
        result.push(
            Entry {
                app: "aerospace".into(),
                scope: Scope::Global,
                keys: key.replace('-', "+"),
                description,
            }
            .normalize()
            .map_err(|e| format!("{key}: {e}"))?,
        );
    }
    Ok(result)
}

// Only extract a simple application name from a literal macOS launcher.
// Never evaluate a command or fall back to displaying raw shell text.
fn launcher(cmd: &str) -> Option<&str> {
    let arg = cmd.strip_prefix("exec-and-forget /usr/bin/open -a ")?;
    let name = if let Some(quoted) = arg.strip_prefix('"') {
        quoted.strip_suffix('"')?
    } else if arg.contains(' ') {
        return None;
    } else {
        arg
    };
    (name.starts_with(|c: char| c.is_alphanumeric())
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " ._-".contains(c)))
    .then_some(name)
}

fn workspace(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
}

fn describe(commands: &[&str]) -> Option<String> {
    let cmd = match commands {
        [cmd] => cmd.trim(),
        [first, second] => {
            let target = first.strip_prefix("workspace ")?;
            if !workspace(target) {
                return None;
            }
            return Some(format!(
                "Open or focus {} on workspace {target}",
                launcher(second)?
            ));
        }
        _ => return None,
    };
    if let Some(name) = launcher(cmd) {
        return Some(format!("Open or focus {name}"));
    }
    let words: Vec<_> = cmd.split_whitespace().collect();
    Some(match words.as_slice() {
        // Recognize the exact optional Keydex launcher used by the dotfiles.
        _ if cmd
            == r#"exec-and-forget test -x "$HOME/.local/bin/keydex" && "$HOME/.local/bin/keydex" show "$HOME/.config/keydex/catalog.json""# =>
        {
            "Open Keydex shortcut palette".into()
        }
        ["fullscreen"] => "Toggle fullscreen".into(),
        ["close"] => "Close window".into(),
        ["balance-sizes"] => "Balance window sizes".into(),
        ["layout", "tiles", "horizontal", "vertical"] => "Rotate split".into(),
        ["layout", "floating", "tiling"] => "Toggle floating".into(),
        ["workspace-back-and-forth"] => "Return to last workspace".into(),
        ["workspace", "--wrap-around", "next"] => "Next workspace".into(),
        ["workspace", "--wrap-around", "prev"] => "Previous workspace".into(),
        ["workspace", id] if workspace(id) => format!("Switch to workspace {id}"),
        ["move-node-to-workspace", id] if workspace(id) => format!("Send window to workspace {id}"),
        ["move-node-to-workspace", "--focus-follows-window", id] if workspace(id) => {
            format!("Move to workspace {id} and follow")
        }
        [
            action @ ("focus" | "move"),
            dir @ ("left" | "right" | "up" | "down"),
        ] => {
            let verb = if *action == "focus" {
                "Focus"
            } else {
                "Move window"
            };
            format!("{verb} {dir}")
        }
        ["resize", axis @ ("width" | "height"), amount] if amount.starts_with(['+', '-']) => {
            let n = amount.parse::<i32>().ok()?;
            let verb = if n > 0 { "Increase" } else { "Decrease" };
            format!("{verb} window {axis} by {}", n.unsigned_abs())
        }
        _ => return None,
    })
}
