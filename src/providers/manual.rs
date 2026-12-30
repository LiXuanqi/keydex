use crate::catalog::{Binding, Entry};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manual {
    bindings: Vec<Entry>,
}

pub fn parse(text: &str) -> Result<Vec<Binding>, String> {
    let input: Manual = toml::from_str(text).map_err(|e| e.to_string())?;
    input
        .bindings
        .into_iter()
        .enumerate()
        .map(|(index, entry)| {
            entry
                .normalize()
                .map_err(|e| format!("binding {}: {e}", index + 1))
        })
        .collect()
}
