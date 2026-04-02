//! CLI entry (thin wrapper over `guardian::scan_with_source`).

use anyhow::Result;
use guardian::{scan_with_source, ScanOptions};

#[tokio::main]
async fn main() -> Result<()> {
    let project_dir = std::env::current_dir()?;
    let opts = ScanOptions::default();
    let report = scan_with_source(&project_dir, None, None, &opts).await?;

    eprintln!(
        "packages_checked={} issues={} diagnostics={}",
        report.packages_checked,
        report.issues.len(),
        report.diagnostics.len()
    );
    if report.has_errors() {
        std::process::exit(1);
    }
    Ok(())
}
