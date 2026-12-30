use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    #[default]
    App,
    Global,
}

impl Scope {
    fn is_app(&self) -> bool {
        *self == Self::App
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub app: String,
    #[serde(default)]
    pub scope: Scope,
    pub keys: String,
    pub description: String,
}

// Field order defines both the identity and stable sort order.
#[derive(Debug, Serialize, Eq, PartialEq, Ord, PartialOrd)]
pub struct Binding {
    pub app: String,
    #[serde(skip_serializing_if = "Scope::is_app")]
    pub scope: Scope,
    pub keys: [String; 1],
    pub description: String,
}

impl Entry {
    pub fn normalize(self) -> Result<Binding, String> {
        let app = self.app.trim().to_ascii_lowercase();
        if !app.starts_with(|c: char| c.is_ascii_alphanumeric())
            || !app
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
        {
            return Err("invalid app ID".into());
        }
        let description = self.description.trim().to_owned();
        if description.is_empty() {
            return Err("empty description".into());
        }
        Ok(Binding {
            app,
            scope: self.scope,
            keys: [chord(&self.keys)?],
            description,
        })
    }
}

fn chord(input: &str) -> Result<String, String> {
    let order = ["ctrl", "alt", "cmd", "shift", "super", "meta"];
    let lower = input.to_ascii_lowercase();
    let mut modifiers = Vec::new();
    let mut key = None;
    for token in lower.split('+').map(str::trim) {
        let token = match token {
            "option" => "alt",
            "command" => "cmd",
            "control" => "ctrl",
            other => other,
        };
        if let Some(i) = order.iter().position(|m| *m == token) {
            if modifiers.contains(&i) {
                return Err(format!("duplicate modifier {token}"));
            }
            modifiers.push(i);
        } else if !token.starts_with(|c: char| c.is_ascii_alphanumeric())
            || !token
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
            || key.replace(token).is_some()
        {
            return Err(format!("expected one base key in {input:?}"));
        }
    }
    modifiers.sort_unstable();
    let mut parts: Vec<_> = modifiers.into_iter().map(|i| order[i]).collect();
    parts.push(key.ok_or("missing base key")?);
    Ok(parts.join("+"))
}

#[derive(Default)]
pub struct Catalog(BTreeMap<Binding, BTreeSet<String>>);

#[derive(Serialize)]
pub struct Row {
    #[serde(flatten)]
    pub binding: Binding,
    pub sources: Vec<String>,
}

#[derive(Serialize)]
pub struct Document {
    schema_version: u8,
    pub bindings: Vec<Row>,
}

impl Catalog {
    pub fn extend(&mut self, binding: Binding, sources: BTreeSet<String>) {
        self.0.entry(binding).or_default().extend(sources);
    }
    pub fn insert(&mut self, binding: Binding, source: &str) {
        self.0.entry(binding).or_default().insert(source.to_owned());
    }

    pub fn finish(self) -> Document {
        let bindings = self
            .0
            .into_iter()
            .map(|(binding, sources)| Row {
                binding,
                sources: sources.into_iter().collect(),
            })
            .collect();
        Document {
            schema_version: 1,
            bindings,
        }
    }
}

impl Document {
    pub fn conflicts(&self) -> Vec<(&Row, &Row)> {
        let mut groups: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
        let mut result = Vec::new();
        for row in &self.bindings {
            let current = &row.binding;
            let group = groups.entry(&current.keys[0]).or_default();
            for &other in group.iter() {
                if other.binding.app == current.app
                    || other.binding.scope == Scope::Global
                    || current.scope == Scope::Global
                {
                    result.push((other, row));
                }
            }
            group.push(row);
        }
        result
    }
}
