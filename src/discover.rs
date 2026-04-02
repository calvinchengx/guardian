//! Discover dependencies from project files (never loads policy from the project directory).

use crate::ecosystem::Ecosystem;
use crate::Dependency;
use anyhow::{bail, Context, Result};
use std::path::Path;

/// Infer ecosystem from explicit `project_type` or on-disk markers.
pub fn infer_ecosystem(project_dir: &Path, project_type: Option<&str>) -> Result<Ecosystem> {
    if let Some(p) = project_type {
        return std::str::FromStr::from_str(p).map_err(|e: String| anyhow::anyhow!(e));
    }
    if project_dir.join("package.json").is_file() {
        return Ok(Ecosystem::Npm);
    }
    if project_dir.join("Cargo.toml").is_file() {
        return Ok(Ecosystem::Cargo);
    }
    bail!("could not infer ecosystem: pass --project-type or add a known manifest (e.g. package.json)");
}

/// Resolve direct dependencies for the ecosystem.
pub fn discover_dependencies(project_dir: &Path, ecosystem: Ecosystem) -> Result<Vec<Dependency>> {
    match ecosystem {
        Ecosystem::Npm => npm_dependencies_from_package_json(&project_dir.join("package.json")),
        _ => bail!("dependency discovery for {ecosystem} is not implemented yet"),
    }
}

fn npm_dependencies_from_package_json(path: &Path) -> Result<Vec<Dependency>> {
    let raw =
        std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let v: serde_json::Value = serde_json::from_str(&raw).context("parse package.json")?;
    let mut out = Vec::new();

    for key in ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"] {
        if let Some(obj) = v.get(key).and_then(|x| x.as_object()) {
            for (name, ver) in obj {
                let version = ver.as_str().map(|s| s.to_string());
                out.push(Dependency {
                    name: name.clone(),
                    version,
                    ecosystem: Ecosystem::Npm,
                });
            }
        }
    }

    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn npm_reads_dependencies() {
        let dir = tempfile::tempdir().unwrap();
        let pj = dir.path().join("package.json");
        let mut f = std::fs::File::create(&pj).unwrap();
        writeln!(
            f,
            r#"{{ "dependencies": {{ "left-pad": "^1.0.0" }}, "devDependencies": {{ "eslint": "8" }} }}"#
        )
        .unwrap();
        let deps = npm_dependencies_from_package_json(&pj).unwrap();
        assert_eq!(deps.len(), 2);
        assert!(deps.iter().any(|d| d.name == "left-pad"));
    }
}
