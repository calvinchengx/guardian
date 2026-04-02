//! Package metadata timestamps and strict UTC parsing.

use anyhow::{bail, Result};
use time::UtcOffset;

/// Parse RFC 3339 timestamps that are **UTC only** (`Z` or `+00:00`). Rejects other offsets
/// so results are not silently wrong.
pub fn parse_rfc3339_utc_strict(s: &str) -> Result<time::OffsetDateTime> {
    let odt = time::OffsetDateTime::parse(
        s,
        &time::format_description::well_known::Rfc3339,
    )
    .map_err(|e| anyhow::anyhow!("invalid RFC3339: {e}"))?;
    if odt.offset() != UtcOffset::UTC {
        bail!("only UTC timestamps are supported (use Z or +00:00): {s}");
    }
    Ok(odt)
}

/// Hours since `published` relative to `now` (both UTC).
pub fn age_in_hours(now: time::OffsetDateTime, published: time::OffsetDateTime) -> i64 {
    (now - published).whole_hours()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_zulu() {
        let t = parse_rfc3339_utc_strict("2024-01-15T12:00:00Z").unwrap();
        assert_eq!(t.year(), 2024);
        assert_eq!(t.month() as u8, 1);
    }

    #[test]
    fn rejects_non_utc_offset() {
        let err = parse_rfc3339_utc_strict("2024-01-15T12:00:00+05:30").unwrap_err();
        assert!(
            err.to_string().contains("only UTC"),
            "unexpected: {err}"
        );
    }

    #[test]
    fn age_hours() {
        let a = parse_rfc3339_utc_strict("2024-06-01T00:00:00Z").unwrap();
        let b = parse_rfc3339_utc_strict("2024-06-03T12:00:00Z").unwrap();
        assert_eq!(age_in_hours(b, a), 60);
    }
}
