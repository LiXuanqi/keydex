use std::{env, fs, io::Write, path::PathBuf};

const MANUAL: &str = "shortcuts.toml";

pub fn directory() -> Result<PathBuf, String> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|home| home.join(".config")))
        .map(|root| root.join("keydex"))
        .ok_or_else(|| "Could not locate your home directory. Set XDG_CONFIG_HOME.".into())
}

pub fn init() -> Result<(), String> {
    let dir = directory()?;
    let path = dir.join(MANUAL);
    let create = || -> std::io::Result<()> {
        fs::create_dir_all(&dir)?;
        let mut file = tempfile::NamedTempFile::new_in(&dir)?;
        file.write_all(include_bytes!("../examples/starter.toml"))?;
        file.persist_noclobber(&path)?;
        Ok(())
    };
    create().map_err(|e| format!("{}: {e}", path.display()))?;
    println!(
        "Created {}. Edit it to list your shortcuts.",
        path.display()
    );
    #[cfg(target_os = "macos")]
    println!("Run `keydex show` to open it. This file takes priority over catalog.json.");
    Ok(())
}

#[cfg(any(target_os = "macos", test))]
pub fn discover(dir: &std::path::Path) -> Result<Option<PathBuf>, String> {
    for name in [MANUAL, "catalog.json"] {
        let path = dir.join(name);
        match path.symlink_metadata() {
            Ok(_) => return Ok(Some(path)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_takes_priority_even_when_invalid() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert_eq!(discover(root).unwrap(), None);
        let json = root.join("catalog.json");
        fs::write(&json, include_str!("../docs/catalog.example.json")).unwrap();
        assert_eq!(discover(root).unwrap(), Some(json));
        let manual = root.join(MANUAL);
        fs::write(&manual, "broken").unwrap();
        let selected = discover(root).unwrap().unwrap();
        assert_eq!(selected, manual);
        assert!(crate::ui::load(&selected).is_err());
    }
}
