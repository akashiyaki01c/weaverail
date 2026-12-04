//! ディレクトリ形式のプロジェクト設定データ構造を定義するモジュール。

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use weaverail_model::{id_issuer::IdIssuer, metadata::ProjectMetadata, model::ExtensionProperty};

/// ディレクトリ形式のプロジェクト設定を表す `project.ron`。
#[derive(Serialize, Deserialize)]
pub struct ProjectDirectory {
    pub format_version: u32,
    pub header: ProjectHeader,
    pub path: PathSettings,
}

impl Default for ProjectDirectory {
    fn default() -> Self {
        Self {
            format_version: crate::ProjectFormatVersion::V01 as u32,
            header: ProjectHeader::default(),
            path: PathSettings::default(),
        }
    }
}

/// プロジェクト直下の情報（コレクション以外）。
#[derive(Serialize, Deserialize, Default)]
pub struct ProjectHeader {
    pub metadata: ProjectMetadata,
    pub id_issuer: IdIssuer,
    pub version: u32,
    pub properties: ExtensionProperty,
}

/// ファイル配置。
#[derive(Clone, Serialize, Deserialize)]
pub struct PathSettings {
    pub railway_dir: PathBuf,
    pub views_dir: PathBuf,
    pub stations_path: PathBuf,
    pub tracks_path: PathBuf,
    pub segments_path: PathBuf,
    pub lines_path: PathBuf,
    pub train_types_path: PathBuf,
    pub template_trains_path: PathBuf,
    #[serde(default = "default_headway_path")]
    pub headway_path: PathBuf,
    pub timetables_dir: PathBuf,
    pub trains_dir: PathBuf,
    pub diagram_views_path: PathBuf,
}

fn default_headway_path() -> PathBuf {
    PathBuf::from("model").join("railway").join("headway.ron")
}

impl Default for PathSettings {
    fn default() -> Self {
        let railway_dir = PathBuf::from("model").join("railway");
        let views_dir = PathBuf::from("model").join("views");
        Self {
            stations_path: railway_dir.join("stations.ron"),
            tracks_path: railway_dir.join("tracks.ron"),
            segments_path: railway_dir.join("segments.ron"),
            lines_path: railway_dir.join("lines.ron"),
            train_types_path: railway_dir.join("train_types.ron"),
            template_trains_path: railway_dir.join("template_trains.ron"),
            headway_path: default_headway_path(),
            timetables_dir: railway_dir.join("timetables"),
            trains_dir: railway_dir.join("trains"),
            diagram_views_path: views_dir.join("diagram_views.ron"),
            railway_dir,
            views_dir,
        }
    }
}
