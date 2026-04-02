//! Default pipeline construction and filtering.

use crate::checks::existence::ExistenceCheck;
use crate::checks::malicious::MaliciousCheck;
use crate::checks::metadata_probe::MetadataProbe;
use crate::checks::similarity::SimilarityCheck;
use crate::checks::traits::PipelineCheck;

pub fn default_checks(osv_disk_cache: Option<&std::path::Path>) -> Vec<Box<dyn PipelineCheck>> {
    vec![
        Box::new(ExistenceCheck::new()),
        Box::new(SimilarityCheck::new()),
        Box::new(MetadataProbe::new()),
        Box::new(MaliciousCheck::new(osv_disk_cache)),
    ]
}

pub fn pipeline_without(
    exclude: &[&str],
    osv_disk_cache: Option<&std::path::Path>,
) -> Vec<Box<dyn PipelineCheck>> {
    default_checks(osv_disk_cache)
        .into_iter()
        .filter(|c| !exclude.contains(&c.name()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_without_similarity() {
        let p = pipeline_without(&["similarity"], None);
        let names: Vec<_> = p.iter().map(|c| c.name()).collect();
        assert!(!names.contains(&"similarity"));
        assert!(names.contains(&"existence"));
        assert!(names.contains(&"metadata"));
    }

    #[test]
    fn default_includes_all() {
        let p = default_checks(None);
        assert_eq!(p.len(), 4);
    }
}
