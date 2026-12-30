mod keycap;
#[cfg(target_os = "macos")]
mod macos;
mod search;
mod state;

#[cfg(target_os = "macos")]
pub fn show(file: Option<std::path::PathBuf>, fallback: bool) -> Result<(), String> {
    let path = match file {
        Some(path) => path,
        None => {
            let dir = crate::config::directory()?;
            match crate::config::discover(&dir)? {
                Some(path) => path,
                None if fallback => return open(demo()?),
                None => {
                    return Err(format!(
                        "No shortcuts.toml or catalog.json in {}. Run `keydex init` or `keydex demo`.",
                        dir.display()
                    ));
                }
            }
        }
    };
    open(load(&path)?)
}

pub fn demo() -> Result<Document, String> {
    manual(include_str!("../../examples/demo.toml"), "demo")
}

#[cfg(target_os = "macos")]
pub fn open(doc: Document) -> Result<(), String> {
    let items = search::items(&doc);
    macos::show(state::Palette::new(&items, macos::ROWS))
}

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

fn manual(text: &str, source: &str) -> Result<Document, String> {
    let mut catalog = Catalog::default();
    for binding in crate::providers::manual::parse(text)? {
        catalog.insert(binding, source)
    }
    Ok(catalog.finish())
}

pub fn load(path: &Path) -> Result<Document, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("toml") => manual(&text, "manual"),
        Some("json") => json(&text),
        _ => Err("Expected a .json catalog or manual .toml file".into()),
    }
    .map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_matches_readme() {
        let doc = demo().unwrap();
        assert!(doc.conflicts().is_empty());
        let items = search::items(&doc);
        assert_eq!(search::rank(&items, "flscrn")[0].title, "Toggle fullscreen");
    }

    #[test]
    fn manual_shortcuts_are_searchable() {
        let doc = load(Path::new("examples/personal.toml")).unwrap();
        let rows = search::items(&doc);
        let hits = search::rank(&rows, "chrme reopen");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].group, "Chrome");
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
