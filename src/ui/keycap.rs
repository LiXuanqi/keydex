/// Keep the original chord searchable alongside physical and display aliases.
pub fn format(key: &str) -> (Vec<String>, Vec<String>) {
    let display = key
        .strip_prefix("ctrl+alt+")
        .map(|s| format!("Super+{s}"))
        .unwrap_or_else(|| key.to_owned());
    let caps: Vec<_> = display
        .split('+')
        .map(|s| match s {
            "left" => "←".into(),
            "right" => "→".into(),
            "up" => "↑".into(),
            "down" => "↓".into(),
            "cmd" => "⌘".into(),
            "shift" => "⇧".into(),
            "alt" => "⌥".into(),
            "ctrl" => "⌃".into(),
            "minus" => "−".into(),
            "equal" => "=".into(),
            "enter" => "↵".into(),
            other => {
                let mut text = other.to_owned();
                text[..1].make_ascii_uppercase();
                text
            }
        })
        .collect();

    let aliases = vec![
        key.to_owned(),
        display.to_lowercase(),
        display.replace("Super+", "Caps+").to_lowercase(),
        caps.join("+").to_lowercase(),
    ];
    (caps, aliases)
}
