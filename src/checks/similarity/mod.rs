//! Typosquat-style similarity (mutation-based checks to be expanded).

use crate::checks::traits::PipelineCheck;
use crate::checks::{CheckContext, ScanAccumulator};
use crate::ecosystem::Ecosystem;
use crate::report::CheckDiagnostic;
use anyhow::Result;
use async_trait::async_trait;

pub struct SimilarityCheck;

impl SimilarityCheck {
    pub fn new() -> Self {
        Self
    }
}

/// Compare package names according to ecosystem case rules (no extra wrapper fn).
pub fn names_equivalent(ecosystem: Ecosystem, a: &str, b: &str) -> bool {
    if ecosystem.is_case_insensitive() {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

#[async_trait]
impl PipelineCheck for SimilarityCheck {
    fn name(&self) -> &'static str {
        "similarity"
    }

    async fn execute(
        &self,
        _ctx: &CheckContext<'_>,
        _acc: &mut ScanAccumulator,
        _diagnostics: &mut Vec<CheckDiagnostic>,
    ) -> Result<()> {
        // Placeholder: mutation generators and popular-package lists land here.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npm_case_insensitive() {
        assert!(names_equivalent(Ecosystem::Npm, "React", "react"));
    }

    #[test]
    fn cargo_case_insensitive() {
        assert!(names_equivalent(Ecosystem::Cargo, "serde", "SERDE"));
    }

    #[test]
    fn go_case_sensitive() {
        assert!(!names_equivalent(Ecosystem::Go, "YAML", "yaml"));
    }
}
