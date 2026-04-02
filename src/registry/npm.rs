//! npm registry (registry.npmjs.org) — minimal existence checks.

use crate::ecosystem::Ecosystem;
use crate::registry::PackageRegistry;
use anyhow::{bail, Result};
use async_trait::async_trait;
/// HTTP client for `registry.npmjs.org`.
pub struct NpmRegistry {
    client: reqwest::Client,
}

impl NpmRegistry {
    pub fn new() -> Result<Self> {
        let client = reqwest::Client::builder()
            .user_agent("guardian/0.1 (supply-chain scanner)")
            .build()?;
        Ok(Self { client })
    }

    fn package_url(name: &str) -> String {
        format!(
            "https://registry.npmjs.org/{}",
            urlencoding::encode(name)
        )
    }
}

#[async_trait]
impl PackageRegistry for NpmRegistry {
    async fn exists(
        &self,
        ecosystem: Ecosystem,
        name: &str,
        _version: Option<&str>,
    ) -> Result<bool> {
        if ecosystem != Ecosystem::Npm {
            bail!("NpmRegistry only supports the npm ecosystem");
        }
        let url = Self::package_url(name);
        let resp = self.client.get(url).send().await?;
        Ok(resp.status().is_success())
    }

    async fn published_at(
        &self,
        ecosystem: Ecosystem,
        _name: &str,
        _version: Option<&str>,
    ) -> Result<Option<String>> {
        if ecosystem != Ecosystem::Npm {
            bail!("NpmRegistry only supports the npm ecosystem");
        }
        Ok(None)
    }
}
