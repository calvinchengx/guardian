//! Registry metadata probes (fetch failures are surfaced, not swallowed).

use crate::checks::traits::PipelineCheck;
use crate::checks::{CheckContext, ScanAccumulator};
use crate::report::CheckDiagnostic;
use anyhow::Result;
use async_trait::async_trait;

pub struct MetadataProbe;

impl MetadataProbe {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl PipelineCheck for MetadataProbe {
    fn name(&self) -> &'static str {
        "metadata"
    }

    async fn execute(
        &self,
        ctx: &CheckContext<'_>,
        _acc: &mut ScanAccumulator,
        diagnostics: &mut Vec<CheckDiagnostic>,
    ) -> Result<()> {
        for dep in ctx.non_internal_deps {
            if let Err(e) = ctx
                .registry
                .published_at(ctx.ecosystem, &dep.name, dep.version.as_deref())
                .await
            {
                diagnostics.push(CheckDiagnostic::new(
                    "metadata",
                    dep.name.clone(),
                    e.to_string(),
                ));
            }
        }
        Ok(())
    }
}
