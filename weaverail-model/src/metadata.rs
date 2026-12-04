//! プロジェクトに関する基本情報。

use serde::{Deserialize, Serialize};

/// プロジェクトに関する基本情報
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Default,
    Serialize,
    Deserialize,
)]
/// プロジェクトに関する基本情報。
pub struct ProjectMetadata {
    /// プロジェクト名
    pub project_name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_empty() {
        let metadata = ProjectMetadata::default();
        assert!(metadata.project_name.is_empty());
    }

    #[test]
    fn serde_roundtrip() {
        let metadata = ProjectMetadata {
            project_name: "阪神電車".to_string(),
        };
        let encoded = ron::to_string(&metadata).unwrap();
        let decoded: ProjectMetadata = ron::from_str(&encoded).unwrap();
        assert_eq!(decoded, metadata);
    }
}
