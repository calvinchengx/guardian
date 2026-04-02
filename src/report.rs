//! Scan output: issues and structured diagnostics.

use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

/// User-visible problem with remediation hints.
#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub package: String,
    pub check: String,
    pub severity: Severity,
    pub message: String,
    pub fix: String,
}

impl Issue {
    pub fn new(package: impl Into<String>, check: impl Into<String>, severity: Severity) -> Self {
        Self {
            package: package.into(),
            check: check.into(),
            severity,
            message: String::new(),
            fix: String::new(),
        }
    }

    pub fn message(mut self, m: impl Into<String>) -> Self {
        self.message = m.into();
        self
    }

    pub fn fix(mut self, f: impl Into<String>) -> Self {
        self.fix = f.into();
        self
    }
}

/// Record of a failed operation so users can see *which* package failed (fail-closed UX).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CheckDiagnostic {
    pub check: String,
    pub package: String,
    pub message: String,
}

impl CheckDiagnostic {
    pub fn new(check: impl Into<String>, package: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            check: check.into(),
            package: package.into(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct ScanReport {
    pub packages_checked: usize,
    pub issues: Vec<Issue>,
    /// Failed registry/metadata operations with package identity preserved.
    pub diagnostics: Vec<CheckDiagnostic>,
}

impl ScanReport {
    pub fn empty() -> Self {
        Self {
            packages_checked: 0,
            issues: vec![],
            diagnostics: vec![],
        }
    }

    pub fn has_errors(&self) -> bool {
        self.issues.iter().any(|i| i.severity == Severity::Error)
    }
}
