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
