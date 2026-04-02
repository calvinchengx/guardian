//! Registry-facing traits (existence, metadata). Implementations may use HTTP or mocks.

pub mod npm;

use crate::ecosystem::Ecosystem;
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait PackageRegistry: Send + Sync {
    /// Returns whether the package exists on the registry for this ecosystem.
    async fn exists(&self, ecosystem: Ecosystem, name: &str, version: Option<&str>) -> Result<bool>;

    /// RFC 3339 UTC publication time for a version, if the registry exposes it.
    async fn published_at(
        &self,
        ecosystem: Ecosystem,
        name: &str,
        version: Option<&str>,
    ) -> Result<Option<String>>;
}

#[cfg(test)]
pub mod mock {
    use super::*;
    use std::sync::Arc;

    type ExistsFn = Arc<dyn Fn(Ecosystem, &str, Option<&str>) -> Result<bool> + Send + Sync>;
    type PublishedFn =
        Arc<dyn Fn(Ecosystem, &str, Option<&str>) -> Result<Option<String>> + Send + Sync>;

    pub struct MockRegistry {
        pub exists_fn: ExistsFn,
        pub published_at_fn: PublishedFn,
    }

    impl MockRegistry {
        pub fn always_exists() -> Self {
            Self {
                exists_fn: Arc::new(|_, _, _| Ok(true)),
                published_at_fn: Arc::new(|_, _, _| Ok(None)),
            }
        }

        pub fn with_exists(
            f: impl Fn(Ecosystem, &str, Option<&str>) -> Result<bool> + Send + Sync + 'static,
        ) -> Self {
            Self {
                exists_fn: Arc::new(f),
                published_at_fn: Arc::new(|_, _, _| Ok(None)),
            }
        }

        pub fn failing_published() -> Self {
            Self {
                exists_fn: Arc::new(|_, _, _| Ok(true)),
                published_at_fn: Arc::new(|_, name, _| {
                    Err(anyhow::anyhow!("registry error for {name}"))
                }),
            }
        }
    }

    #[async_trait]
    impl PackageRegistry for MockRegistry {
        async fn exists(&self, ecosystem: Ecosystem, name: &str, version: Option<&str>) -> Result<bool> {
            (self.exists_fn)(ecosystem, name, version)
        }

        async fn published_at(
            &self,
            ecosystem: Ecosystem,
            name: &str,
            version: Option<&str>,
        ) -> Result<Option<String>> {
            (self.published_at_fn)(ecosystem, name, version)
        }
    }
}
