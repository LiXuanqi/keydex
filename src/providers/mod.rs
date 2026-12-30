mod aerospace;
pub(crate) mod manual;

use crate::catalog::Binding;
use std::{fs, path::Path};

#[derive(PartialEq)]
pub enum Provider {
    Manual,
    AeroSpace,
}

impl Provider {
    pub fn read(&self, path: &Path) -> Result<Vec<Binding>, String> {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        match self {
            Self::Manual => manual::parse(&text),
            Self::AeroSpace => aerospace::parse(&text),
        }
    }
}
