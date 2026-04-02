//! Known malicious / vulnerable packages via OSV (disk cache is optional).

use crate::checks::traits::PipelineCheck;
use crate::checks::{CheckContext, ScanAccumulator};
use crate::report::CheckDiagnostic;
use anyhow::Result;
use async_trait::async_trait;
use std::path::Path;

/// Queries OSV; `osv_disk_cache` is `None` to disable on-disk cache (tests) or `Some(dir)` for cache.
pub struct MaliciousCheck {
    osv_disk_cache: Option<std::path::PathBuf>,
}

impl MaliciousCheck {
    pub fn new(osv_disk_cache: Option<&Path>) -> Self {
        Self {
            osv_disk_cache: osv_disk_cache.map(Path::to_path_buf),
        }
    }

    /// Resolved cache directory for tests / introspection.
    pub fn cache_dir(&self) -> Option<&Path> {
        self.osv_disk_cache.as_deref()
    }
}

#[async_trait]
impl PipelineCheck for MaliciousCheck {
    fn name(&self) -> &'static str {
        "malicious"
    }

    async fn execute(
        &self,
        _ctx: &CheckContext<'_>,
        _acc: &mut ScanAccumulator,
        _diagnostics: &mut Vec<CheckDiagnostic>,
    ) -> Result<()> {
        let _cache = self.osv_disk_cache.as_deref();
        // OSV batch query + optional disk cache under `_cache` — implemented in a follow-up.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn none_vs_some_cache() {
        let a = MaliciousCheck::new(None);
        assert!(a.cache_dir().is_none());
        let b = MaliciousCheck::new(Some(Path::new("/tmp/osv")));
        assert_eq!(b.cache_dir(), Some(Path::new("/tmp/osv")));
    }
}
