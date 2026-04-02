//! Composable checks and shared context.

pub mod existence;
pub mod malicious;
pub mod metadata;
pub mod metadata_probe;
pub mod pipeline;
pub mod similarity;
pub mod traits;

use crate::config::GuardianConfig;
use crate::ecosystem::Ecosystem;
use crate::registry::PackageRegistry;
use crate::report::Issue;
use crate::Dependency;
use crate::ScanOptions;
use std::collections::HashSet;

/// Minimum queries before the error *rate* threshold applies.
pub(crate) const MIN_QUERIES_FOR_RATE: usize = 5;

/// Shared immutable context for all checks.
pub struct CheckContext<'a> {
    pub checkable_deps: &'a [Dependency],
    pub non_internal_deps: &'a [Dependency],
    pub config: &'a GuardianConfig,
    pub registry: &'a dyn PackageRegistry,
    pub ecosystem: Ecosystem,
    pub opts: &'a ScanOptions<'a>,
}

/// Mutable scan state passed through the pipeline.
pub struct ScanAccumulator {
    pub issues: Vec<Issue>,
    pub similarity_flagged: HashSet<String>,
}

impl ScanAccumulator {
    pub fn new() -> Self {
        Self {
            issues: Vec::new(),
            similarity_flagged: HashSet::new(),
        }
    }
}

impl Default for ScanAccumulator {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) fn exceeds_error_threshold(
    error_count: usize,
    total_queries: usize,
    ecosystem: Ecosystem,
) -> bool {
    if error_count == 0 {
        return false;
    }
    if error_count > ecosystem.error_hard_limit() {
        return true;
    }
    if total_queries >= MIN_QUERIES_FOR_RATE {
        let rate = error_count as f64 / total_queries as f64;
        if rate > ecosystem.error_rate_threshold() {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_errors_never_exceeds() {
        assert!(!exceeds_error_threshold(0, 100, Ecosystem::Npm));
    }

    #[test]
    fn hard_limit_triggers() {
        assert!(exceeds_error_threshold(6, 1000, Ecosystem::Npm));
    }

    #[test]
    fn rate_needs_minimum_queries() {
        assert!(!exceeds_error_threshold(2, 2, Ecosystem::Npm));
        assert!(exceeds_error_threshold(4, 5, Ecosystem::Npm));
    }

    #[test]
    fn go_higher_thresholds() {
        assert!(!exceeds_error_threshold(2, 10, Ecosystem::Go));
        assert!(exceeds_error_threshold(3, 10, Ecosystem::Go));
    }
}
