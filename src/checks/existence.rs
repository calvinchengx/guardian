//! Existence verification against a registry.

use crate::checks::traits::PipelineCheck;
use crate::checks::{exceeds_error_threshold, CheckContext, ScanAccumulator};
use crate::report::{CheckDiagnostic, Issue, Severity};
use anyhow::Result;
use async_trait::async_trait;
use std::collections::HashMap;

pub struct ExistenceCheck;

impl ExistenceCheck {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PipelineCheck for ExistenceCheck {
    fn name(&self) -> &'static str {
        "existence"
    }

    async fn execute(
        &self,
        ctx: &CheckContext<'_>,
        acc: &mut ScanAccumulator,
        diagnostics: &mut Vec<CheckDiagnostic>,
    ) -> Result<()> {
        let deps = ctx.checkable_deps;
        let total = deps.len().max(1);
        let mut errors = 0usize;

        for dep in deps {
            match ctx
                .registry
                .exists(ctx.ecosystem, &dep.name, dep.version.as_deref())
                .await
            {
                Ok(true) => {}
                Ok(false) => {
                    acc.issues.push(
                        Issue::new(&dep.name, "existence", Severity::Error)
                            .message("package not found on registry")
                            .fix("verify the name and version or remove the dependency"),
                    );
                }
                Err(e) => {
                    errors += 1;
                    diagnostics.push(CheckDiagnostic::new(
                        "existence",
                        dep.name.clone(),
                        e.to_string(),
                    ));
                }
            }
        }

        if exceeds_error_threshold(errors, total, ctx.ecosystem) {
            acc.issues.push(
                Issue::new("<registry>", "existence", Severity::Error)
                    .message(format!(
                        "too many registry errors ({errors}/{total}) for {}",
                        ctx.ecosystem
                    ))
                    .fix("check network, credentials, and registry status"),
            );
        }

        Ok(())
    }
}

/// Map registry lookup results keyed by `(name, version)` using borrowed keys.
pub fn lookup_map_from_pairs(
    lookups: &[(String, Option<String>, bool)],
) -> HashMap<(&str, Option<&str>), bool> {
    lookups
        .iter()
        .map(|(pkg, ver, exists)| ((pkg.as_str(), ver.as_deref()), *exists))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrowed_lookup_map() {
        let data = vec![
            ("lodash".to_string(), Some("4.17.21".to_string()), true),
            ("b".to_string(), None, false),
        ];
        let m = lookup_map_from_pairs(&data);
        assert_eq!(m.get(&("lodash", Some("4.17.21"))), Some(&true));
        assert_eq!(m.get(&("b", None)), Some(&false));
    }
}
