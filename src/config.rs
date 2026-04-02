//! Configuration loaded only from explicit sources (never from the project tree).

use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct GuardianConfig {
    #[serde(default)]
    pub internal: PackageList,
    #[serde(default)]
    pub allowed: PackageList,
    #[serde(default)]
    pub canonical: HashMap<String, String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PackageList {
    #[serde(default)]
    pub packages: Vec<String>,
}

/// Load TOML config from a path. Callers must ensure the path is outside the scanned project.
pub fn load_config_file(path: &Path) -> Result<GuardianConfig> {
    let raw = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    toml::from_str(&raw).context("parse guardian config TOML")
}

/// Resolve optional config path. `None` means default (empty) policy — never read from the project tree here.
pub fn resolve_config(config_source: Option<&str>) -> Result<GuardianConfig> {
    match config_source {
        None => Ok(GuardianConfig::default()),
        Some(path) => load_config_file(Path::new(path)),
    }
}
