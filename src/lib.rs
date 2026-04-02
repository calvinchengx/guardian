#![forbid(unsafe_code)]

pub mod cache;
pub mod checks;
pub mod config;
pub mod discover;
pub mod ecosystem;
pub mod registry;
pub mod report;

pub use ecosystem::Ecosystem;
pub use report::{CheckDiagnostic, Issue, ScanReport, Severity};

use crate::checks::pipeline;
use crate::checks::{CheckContext, ScanAccumulator};
use crate::config::GuardianConfig;
use crate::registry::PackageRegistry;
use anyhow::Result;
use std::collections::HashSet;
use std::path::Path;

/// A resolved dependency (direct or from a lockfile in future).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    pub name: String,
    pub version: Option<String>,
    pub ecosystem: Ecosystem,
}

/// Runtime options for a scan (single struct instead of many positional flags).
pub struct ScanOptions<'a> {
    pub deep: bool,
    pub paranoid: bool,
    pub no_cache: bool,
    pub cache_dir: Option<&'a Path>,
    /// `None` disables OSV on-disk cache; `Some(dir)` enables it under that path.
    pub osv_disk_cache: Option<&'a Path>,
    pub skip_hash_check: bool,
}

impl Default for ScanOptions<'_> {
    fn default() -> Self {
        Self {
            deep: false,
            paranoid: false,
            no_cache: false,
            cache_dir: None,
            osv_disk_cache: None,
            skip_hash_check: false,
        }
    }
}

/// Deterministic hash of project path + sorted dependency tuples.
pub fn scan_hash(project_dir: &Path, deps: &[Dependency]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let mut tuples: Vec<(&str, Option<&str>, &str)> = deps
        .iter()
        .map(|d| (d.name.as_str(), d.version.as_deref(), d.ecosystem.as_str()))
        .collect();
    tuples.sort();
    tuples.hash(&mut hasher);
    project_dir.hash(&mut hasher);
    hasher.finish()
}

pub fn cache_base(cache_dir: Option<&Path>, hash: u64) -> Option<std::path::PathBuf> {
    cache_dir.map(|d| d.join(format!("{hash:016x}")))
}

/// Split dependencies into those subject to typosquat/existence checks vs all non-internal (metadata, OSV).
pub fn partition_dependencies(
    deps: &[Dependency],
    config: &GuardianConfig,
) -> (Vec<Dependency>, Vec<Dependency>) {
    let internal: HashSet<_> = config.internal.packages.iter().cloned().collect();
    let allowed: HashSet<_> = config.allowed.packages.iter().cloned().collect();
    let mut non_internal = Vec::new();
    let mut checkable = Vec::new();
    for d in deps {
        if internal.contains(&d.name) {
            continue;
        }
        non_internal.push(d.clone());
        if !allowed.contains(&d.name) {
            checkable.push(d.clone());
        }
    }
    (checkable, non_internal)
}

/// Run the full check pipeline on resolved dependencies (used by `scan_with_source` and tests).
pub async fn scan_deps(
    deps: &[Dependency],
    ecosystem: Ecosystem,
    config: &GuardianConfig,
    opts: &ScanOptions<'_>,
    registry: &dyn PackageRegistry,
) -> Result<ScanReport> {
    let (checkable, non_internal) = partition_dependencies(deps, config);
    let ctx = CheckContext {
        checkable_deps: &checkable,
        non_internal_deps: &non_internal,
        config,
        registry,
        ecosystem,
        opts,
    };

    let checks = pipeline::default_checks(opts.osv_disk_cache);
    let mut acc = ScanAccumulator::new();
    let mut diagnostics = Vec::new();
    for c in checks {
        c.execute(&ctx, &mut acc, &mut diagnostics).await?;
    }

    Ok(ScanReport {
        packages_checked: deps.len(),
        issues: acc.issues,
        diagnostics,
    })
}

/// Discover dependencies, compute cache key once, and run checks using the npm registry client.
pub async fn scan_with_source(
    project_dir: &Path,
    project_type: Option<&str>,
    config_source: Option<&str>,
    opts: &ScanOptions<'_>,
) -> Result<ScanReport> {
    let config = config::resolve_config(config_source)?;
    let ecosystem = discover::infer_ecosystem(project_dir, project_type)?;
    let deps = discover::discover_dependencies(project_dir, ecosystem)?;

    let hash = scan_hash(project_dir, &deps);
    let _cache_base = cache_base(opts.cache_dir, hash);

    if !opts.skip_hash_check {
        // Reserved: restore/skip from `_cache_base` when manifest unchanged.
    }

    let registry = crate::registry::npm::NpmRegistry::new()?;
    if ecosystem != Ecosystem::Npm {
        anyhow::bail!("registry client is only implemented for npm in this release");
    }

    scan_deps(&deps, ecosystem, &config, opts, &registry).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::mock::MockRegistry;

    #[test]
    fn scan_hash_stable() {
        let p = Path::new("/tmp/proj");
        let deps = vec![Dependency {
            name: "a".into(),
            version: Some("1".into()),
            ecosystem: Ecosystem::Npm,
        }];
        assert_eq!(scan_hash(p, &deps), scan_hash(p, &deps));
    }

    #[test]
    fn cache_base_joins_hash() {
        let p = Path::new("/var/cache/guardian");
        let h = scan_hash(Path::new("/x"), &[]);
        let b = cache_base(Some(p), h).unwrap();
        assert!(b.to_string_lossy().contains(&format!("{h:016x}")));
    }

    #[test]
    fn partition_internal_and_allowed() {
        let config = GuardianConfig {
            internal: crate::config::PackageList {
                packages: vec!["@corp/internal".into()],
            },
            allowed: crate::config::PackageList {
                packages: vec!["legacy".into()],
            },
            ..Default::default()
        };
        let deps = vec![
            Dependency {
                name: "@corp/internal".into(),
                version: None,
                ecosystem: Ecosystem::Npm,
            },
            Dependency {
                name: "legacy".into(),
                version: None,
                ecosystem: Ecosystem::Npm,
            },
            Dependency {
                name: "left-pad".into(),
                version: Some("1".into()),
                ecosystem: Ecosystem::Npm,
            },
        ];
        let (checkable, non_internal) = partition_dependencies(&deps, &config);
        assert_eq!(checkable.len(), 1);
        assert_eq!(checkable[0].name, "left-pad");
        assert_eq!(non_internal.len(), 2);
    }

    #[tokio::test]
    async fn existence_error_surfaces_in_diagnostics() {
        let deps = vec![Dependency {
            name: "pkg".into(),
            version: None,
            ecosystem: Ecosystem::Npm,
        }];
        let config = GuardianConfig::default();
        let opts = ScanOptions::default();
        let reg = MockRegistry::with_exists(|_, _, _| Err(anyhow::anyhow!("timeout")));
        let report = scan_deps(&deps, Ecosystem::Npm, &config, &opts, &reg)
            .await
            .unwrap();
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.check == "existence" && d.package == "pkg"),
            "{:?}",
            report.diagnostics
        );
    }

    #[tokio::test]
    async fn metadata_error_surfaces_in_diagnostics() {
        let deps = vec![Dependency {
            name: "x".into(),
            version: None,
            ecosystem: Ecosystem::Npm,
        }];
        let config = GuardianConfig::default();
        let opts = ScanOptions::default();
        let reg = MockRegistry::failing_published();
        let report = scan_deps(&deps, Ecosystem::Npm, &config, &opts, &reg)
            .await
            .unwrap();
        assert!(report.diagnostics.iter().any(|d| d.check == "metadata"));
    }
}
