//! プロジェクト全体を管理する最上位の単位

use serde::{Deserialize, Serialize};

use crate::{
    error::ModelError,
    id_issuer::IdIssuer,
    identity::ObjectReference,
    metadata::ProjectMetadata,
    model::{DiagramViewSettingsId, ExtensionProperty},
    primitives::{propatiable::PropertiableObject, total_sizable::TotalSizable},
    railway_data::RailwayData,
    stats::ProjectStats,
    views::Views,
};

/// Weaverail プロジェクト全体を表す正規データ構造
///
/// 鉄道データ、ビュー、ID 発行状態、メタデータ、拡張プロパティを 1 つにまとめる
/// 永続化やコマンド適用の基準となるルートオブジェクトとして扱う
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
pub struct WeaverailProject {
    /// プロジェクトに関する基本情報
    #[dna(read_only)]
    pub metadata: ProjectMetadata,
    /// 鉄道・運行に関するドメインデータ
    pub railway: RailwayData,
    /// 表示・編集のためのビュー定義
    pub views: Views,
    /// プロジェクト内で一意なIDの発行状態
    #[dna(read_only)]
    pub id_issuer: IdIssuer,
    /// 変更バージョン
    #[dna(read_only)]
    pub version: u32,
    /// プロジェクトの拡張プロパティ
    pub properties: ExtensionProperty,
}

impl WeaverailProject {
    /// プロジェクト全体の不変条件を検証する
    ///
    /// `railway` と `views` の検証を順に実行する
    /// 不整合があれば最初に見つかった [`ModelError`] を返す
    pub fn validate(&self) -> Result<(), ModelError> {
        self.railway.validate()?;
        self.views.validate(&self.railway)?;
        Ok(())
    }

    /// 指定したダイヤグラムビューの整合性を検証する
    ///
    /// ビュー定義と `RailwayData` の参照関係を確認する
    pub fn validate_diagram_view_settings(
        &self,
        id: DiagramViewSettingsId,
    ) -> Result<(), ModelError> {
        self.views.validate_diagram_view_settings(&self.railway, id)
    }

    /// 指定オブジェクトを参照している箇所を列挙する
    ///
    /// `railway` と `views` の参照をまとめて返す
    pub fn references_to(
        &self,
        target: crate::identity::ObjectId,
    ) -> Vec<ObjectReference> {
        let mut found = self.railway.references_to(target);
        found.extend(self.views.references_to(target));
        found
    }

    /// 指定オブジェクトがどこかから参照されているかを返す
    pub fn is_referenced(&self, target: crate::identity::ObjectId) -> bool {
        !self.references_to(target).is_empty()
    }

    /// プロジェクト規模とメモリ概算を返す
    pub fn stats(&self) -> ProjectStats {
        let stack_memory_bytes = self.get_stack_memory_size();
        let heap_memory_bytes = self.get_heap_memory_size();
        ProjectStats {
            station_count: self.railway.stations.len(),
            track_count: self.railway.tracks.len(),
            segment_count: self.railway.segments.len(),
            line_count: self.railway.lines.len(),
            train_type_count: self.railway.train_types.len(),
            template_train_count: self.railway.template_trains.len(),
            timetable_count: self.railway.timetables.len(),
            train_count: self.railway.trains.len(),
            diagram_view_count: self.views.diagram_views.len(),
            stack_memory_bytes,
            heap_memory_bytes,
            total_memory_bytes: stack_memory_bytes + heap_memory_bytes,
        }
    }
}

impl PropertiableObject for WeaverailProject {
    fn get_property(&self, id: &str) -> Option<&crate::path::Heddle> {
        self.properties.get(id)
    }

    fn set_property(
        &mut self,
        id: &str,
        value: crate::path::Heddle,
    ) -> Option<crate::path::Heddle> {
        self.properties.set(id, value)
    }

    fn remove_property(&mut self, id: &str) -> Option<crate::path::Heddle> {
        self.properties.remove(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        identity::{ObjectId, ObjectKind},
        model::{
            DiagramViewSegment, DiagramViewSettings, DiagramViewSettingsId, LineSegment,
            LineSegmentId, SegmentRef, Station, StationId, Track, TrackId, diagram_view_settings,
        },
        path::Heddle,
    };

    fn station_id(value: u32) -> StationId {
        StationId::new(weaverail_model_id(value))
    }

    fn weaverail_model_id(value: u32) -> crate::model::id::WeaverailId {
        crate::model::id::WeaverailId::new(value)
    }

    fn project_with_track() -> (WeaverailProject, StationId, TrackId) {
        let mut project = WeaverailProject::default();
        let station_id = station_id(1);
        let track_id = TrackId::new(weaverail_model_id(2));
        project
            .railway
            .add_station(Station::new(station_id, "梅田"))
            .unwrap();
        project
            .railway
            .add_track(Track::new(track_id, station_id, "1番線"))
            .unwrap();
        (project, station_id, track_id)
    }

    #[test]
    fn default_project_is_valid() {
        assert!(WeaverailProject::default().validate().is_ok());
    }

    #[test]
    fn validate_propagates_railway_error() {
        let mut project = WeaverailProject::default();
        let track_id = TrackId::new(weaverail_model_id(2));
        project.railway.tracks.insert(
            track_id,
            Track::new(track_id, station_id(99), "1番線"),
        );
        assert_eq!(project.validate(), Err(ModelError::ObjectNotFound));
    }

    #[test]
    fn validate_propagates_view_error() {
        let mut project = WeaverailProject::default();
        let view_id = DiagramViewSettingsId::new(weaverail_model_id(1));
        project.views.diagram_views.insert(
            view_id,
            DiagramViewSettings {
                id: view_id,
                name: "標準".to_string(),
                segments: vec![DiagramViewSegment::StationBetween {
                    segment: SegmentRef {
                        segment_id: LineSegmentId::new(weaverail_model_id(99)),
                        is_reversed: false,
                    },
                }],
                properties: ExtensionProperty::new(),
            },
        );
        assert_eq!(project.validate(), Err(ModelError::ObjectNotFound));
        assert_eq!(
            project.validate_diagram_view_settings(view_id),
            Err(ModelError::ObjectNotFound)
        );
    }

    #[test]
    fn references_to_collects_railway_and_view_references() {
        let (mut project, station_id, track_id) = project_with_track();
        let segment_id = LineSegmentId::new(weaverail_model_id(3));
        let view_id = DiagramViewSettingsId::new(weaverail_model_id(4));
        project
            .railway
            .add_segment(LineSegment::new(segment_id, station_id, station_id))
            .unwrap();
        project.views.diagram_views.insert(
            view_id,
            DiagramViewSettings {
                id: view_id,
                name: "標準".to_string(),
                segments: vec![DiagramViewSegment::StationBetween {
                    segment: SegmentRef {
                        segment_id,
                        is_reversed: false,
                    },
                }],
                properties: ExtensionProperty::new(),
            },
        );

        let station_refs = project.references_to(ObjectId::from(station_id));
        assert!(
            station_refs
                .iter()
                .any(|reference| reference.source == ObjectId::from(track_id))
        );

        let segment_refs = project.references_to(ObjectId::from(segment_id));
        assert!(segment_refs.iter().any(|reference| {
            reference.source == ObjectId::new(ObjectKind::DiagramViewSettings, 4)
        }));

        assert!(project.is_referenced(ObjectId::from(segment_id)));
        assert!(!project.is_referenced(ObjectId::new(ObjectKind::Train, 123)));
    }

    #[test]
    fn stats_counts_each_collection() {
        let (mut project, station_id, track_id) = project_with_track();
        let segment_id = LineSegmentId::new(weaverail_model_id(3));
        project
            .railway
            .add_segment(LineSegment::new(segment_id, station_id, station_id))
            .unwrap();

        let stats = project.stats();
        assert_eq!(stats.station_count, 1);
        assert_eq!(stats.track_count, 1);
        assert_eq!(stats.segment_count, 1);
        assert_eq!(stats.line_count, 0);
        assert_eq!(stats.train_type_count, 0);
        assert_eq!(stats.template_train_count, 0);
        assert_eq!(stats.timetable_count, 0);
        assert_eq!(stats.train_count, 0);
        assert_eq!(stats.diagram_view_count, 0);
        assert!(stats.stack_memory_bytes > 0);
        assert_eq!(
            stats.total_memory_bytes,
            stats.stack_memory_bytes + stats.heap_memory_bytes
        );
        let _ = track_id;
    }

    #[test]
    fn project_properties_are_manageable() {
        let mut project = WeaverailProject::default();
        let value = Heddle::String("demo".to_string());

        assert!(project.set_property("name", value.clone()).is_none());
        assert_eq!(project.get_property("name"), Some(&value));
        assert_eq!(project.remove_property("name"), Some(value));
        assert!(project.get_property("name").is_none());
    }

    #[test]
    fn diagram_view_validation_matches_view_contract() {
        let (mut project, station_id, _) = project_with_track();
        let segment_id = LineSegmentId::new(weaverail_model_id(3));
        let view_id = DiagramViewSettingsId::new(weaverail_model_id(4));
        project
            .railway
            .add_segment(LineSegment::new(segment_id, station_id, station_id))
            .unwrap();
        project.views.diagram_views.insert(
            view_id,
            DiagramViewSettings {
                id: view_id,
                name: "標準".to_string(),
                segments: vec![diagram_view_settings::DiagramViewSegment::Black { scale: 1.0 }],
                properties: ExtensionProperty::new(),
            },
        );

        assert!(project.validate().is_ok());
        assert!(
            project
                .validate_diagram_view_settings(DiagramViewSettingsId::new(
                    weaverail_model_id(99)
                ))
                .is_err()
        );
    }
}

