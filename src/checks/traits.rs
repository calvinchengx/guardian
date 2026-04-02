//! Pipeline check trait (separate module to avoid circular imports with `pipeline`).

use crate::checks::{CheckContext, ScanAccumulator};
use crate::report::CheckDiagnostic;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait PipelineCheck: Send + Sync {
    fn name(&self) -> &'static str;

    async fn execute(
        &self,
        ctx: &CheckContext<'_>,
        acc: &mut ScanAccumulator,
        diagnostics: &mut Vec<CheckDiagnostic>,
    ) -> Result<()>;
}
