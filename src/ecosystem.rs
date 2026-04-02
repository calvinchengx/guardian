//! Ecosystem identifiers (registries) Guardian supports.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ecosystem {
    Npm,
    Pypi,
    Cargo,
    Go,
    Ruby,
    Php,
    Jvm,
    Dotnet,
}

impl Ecosystem {
    pub fn as_str(self) -> &'static str {
        match self {
            Ecosystem::Npm => "npm",
            Ecosystem::Pypi => "pypi",
            Ecosystem::Cargo => "cargo",
            Ecosystem::Go => "go",
            Ecosystem::Ruby => "ruby",
            Ecosystem::Php => "php",
            Ecosystem::Jvm => "jvm",
            Ecosystem::Dotnet => "dotnet",
        }
    }

    /// Whether package names are compared case-insensitively for this ecosystem.
    pub fn is_case_insensitive(self) -> bool {
        matches!(self, Ecosystem::Npm | Ecosystem::Pypi | Ecosystem::Cargo)
    }

    /// Hard limit on tolerated errors before failing closed (per check batch).
    pub fn error_hard_limit(self) -> usize {
        match self {
            Ecosystem::Go => 10,
            _ => 5,
        }
    }

    /// Fraction of failed queries above which the scan fails closed (when enough samples).
    pub fn error_rate_threshold(self) -> f64 {
        match self {
            Ecosystem::Go => 0.25,
            Ecosystem::Jvm => 0.20,
            _ => 0.10,
        }
    }
}

impl std::fmt::Display for Ecosystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for Ecosystem {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "npm" | "node" | "javascript" | "js" => Ok(Ecosystem::Npm),
            "pypi" | "python" | "pip" => Ok(Ecosystem::Pypi),
            "cargo" | "rust" | "crates" => Ok(Ecosystem::Cargo),
            "go" | "golang" => Ok(Ecosystem::Go),
            "ruby" | "gems" => Ok(Ecosystem::Ruby),
            "php" | "composer" => Ok(Ecosystem::Php),
            "jvm" | "java" | "maven" | "gradle" => Ok(Ecosystem::Jvm),
            "dotnet" | ".net" | "nuget" => Ok(Ecosystem::Dotnet),
            other => Err(format!("unknown ecosystem: {other}")),
        }
    }
}
