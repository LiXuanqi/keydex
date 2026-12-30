use crate::catalog::{Catalog, Document, Entry, Scope};
use serde::Deserialize;
use std::{collections::BTreeSet, fs, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    schema_version: u32,
    bindings: Vec<Record>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    app: String,
    #[serde(default)]
    scope: Scope,
    keys: [String; 1],
    description: String,
    sources: Option<BTreeSet<String>>,
}

fn json(text: &str) -> Result<Document, String> {
    let input: Input = serde_json::from_str(text).map_err(|e| format!("Invalid catalog: {e}"))?;
    if input.schema_version != 1 {
        return Err(format!(
            "Unsupported catalog version {}",
            input.schema_version
        ));
    }
    let mut catalog = Catalog::default();
    for row in input.bindings {
        let [keys] = row.keys;
        let entry = Entry {
            app: row.app,
            scope: row.scope,
            keys,
            description: row.description,
        };
        let sources = row
            .sources
            .unwrap_or_else(|| BTreeSet::from(["catalog".into()]));
        if sources.is_empty() || sources.iter().any(|s| s.trim().is_empty()) {
            return Err("Invalid catalog sources".into());
        }
        catalog.extend(entry.normalize()?, sources);
    }
    Ok(catalog.finish())
}

pub fn load(path: &Path) -> Result<Document, String> {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("toml") => {
            let mut catalog = Catalog::default();
            for binding in crate::read_input(path, true)? {
                catalog.insert(binding, "manual")
            }
            Ok(catalog.finish())
        }
        Some("json") => {
            json(&fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?)
        }
        _ => Err("Expected a .json catalog or manual .toml file".into()),
    }
}

pub struct Item {
    pub app: String,
    pub title: String,
    pub caps: Vec<String>,
    pub detail: String,
    pub conflict: bool,
    search: String,
}

pub fn items(doc: &Document) -> Vec<Item> {
    let conflicts = doc
        .conflicts()
        .into_iter()
        .flat_map(|(a, b)| [a, b])
        .map(|r| &r.binding)
        .collect::<BTreeSet<_>>();
    let mut rows: Vec<_> = doc
        .bindings
        .iter()
        .map(|r| {
            let b = &r.binding;
            let key = &b.keys[0];
            let display = key
                .strip_prefix("ctrl+alt+")
                .map(|s| format!("Super+{s}"))
                .unwrap_or_else(|| key.clone());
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
            let app = match b.app.as_str() {
                "aerospace" => "AeroSpace".to_owned(),
                other => other.to_owned(),
            };
            let scope = if b.scope == Scope::Global {
                "Global"
            } else {
                "App"
            };
            let conflict = conflicts.contains(&r.binding);
            let detail = format!(
                "{}{}  ·  {}",
                if conflict {
                    "Possible conflict  ·  "
                } else {
                    ""
                },
                scope,
                r.sources.join(", ")
            );
            let search = format!(
                "{} {} {} {} {} {} {}",
                app,
                b.description,
                key,
                display,
                display.replace("Super+", "Caps+"),
                caps.join("+"),
                detail
            )
            .to_lowercase();
            Item {
                app,
                title: b.description.clone(),
                caps,
                detail,
                conflict,
                search,
            }
        })
        .collect();
    rows.sort_by(|a, b| (&a.app, &a.title).cmp(&(&b.app, &b.title)));
    rows
}

impl Item {
    pub fn matches(&self, query: &str) -> bool {
        query
            .split_whitespace()
            .all(|word| self.search.contains(word))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_aliases_and_conflicts() {
        let data = json(include_str!("../docs/catalog.example.json")).unwrap();
        let rows = items(&data);
        assert_eq!(rows.iter().filter(|r| r.conflict).count(), 2);
        let row = rows.iter().find(|r| r.matches("aerospace caps+f")).unwrap();
        assert!(row.matches("fullscreen super+f ctrl+alt+f"));
        assert!(row.detail.contains("personal"));
    }
    #[test]
    fn reject_unknown_version() {
        assert!(
            json(r#"{"schema_version":2,"bindings":[]}"#)
                .err()
                .unwrap()
                .contains("version 2")
        );
    }
}
