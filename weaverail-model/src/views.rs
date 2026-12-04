//! RailwayData を異なる観点から表示・編集するためのビュー定義。

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::{
    error::ModelError,
    identity::{ObjectId, ObjectReference},
    model::{DiagramViewSegment, DiagramViewSettings, DiagramViewSettingsId},
    railway_data::RailwayData,
};

/// ビュー定義の集合
///
/// `Views` は [`RailwayData`] の実体を所有しない
/// ビューが参照する駅間などの実体は `RailwayData` 側にあり、検証時に整合性を確認する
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
pub struct Views {
    /// ダイヤグラムビューの集合
    pub diagram_views: IndexMap<DiagramViewSettingsId, DiagramViewSettings>,
    // 将来: station_timetable_views, train_timetable_views, running_curve_views
}

impl Views {
    /// ビュー定義の不変条件を検証する。
    pub fn validate(&self, railway: &RailwayData) -> Result<(), ModelError> {
        for id in self.diagram_views.keys() {
            self.validate_diagram_view_settings(railway, *id)?;
        }
        Ok(())
    }

    /// 指定されたダイヤグラムビューが参照する駅間が存在するかを検証する。
    pub fn validate_diagram_view_settings(
        &self,
        railway: &RailwayData,
        view_id: DiagramViewSettingsId,
    ) -> Result<(), ModelError> {
        let view = self
            .diagram_views
            .get(&view_id)
            .ok_or(ModelError::ObjectNotFound)?;
        for segment in &view.segments {
            if let DiagramViewSegment::StationBetween { segment } = segment {
                railway
                    .segments
                    .get(&segment.segment_id)
                    .ok_or(ModelError::ObjectNotFound)?;
            }
        }
        Ok(())
    }

    /// ビューが参照しているオブジェクトを列挙する。
    pub fn references_to(&self, target: ObjectId) -> Vec<ObjectReference> {
        let mut found = Vec::new();
        for (id, view) in &self.diagram_views {
            let source = ObjectId::from(*id);
            for segment in &view.segments {
                if let DiagramViewSegment::StationBetween { segment } = segment {
                    let target_object = ObjectId::from(segment.segment_id);
                    if target_object == target {
                        found.push(ObjectReference::new(
                            source,
                            target_object,
                            "segments.segment_id",
                        ));
                    }
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        ExtensionProperty, LineSegment, LineSegmentId, SegmentRef, Station, StationId,
        DiagramViewSettingsId,
    };

    fn view_with_segment(
        view_id: DiagramViewSettingsId,
        segment_id: LineSegmentId,
    ) -> DiagramViewSettings {
        DiagramViewSettings {
            id: view_id,
            name: "標準".to_string(),
            segments: vec![
                DiagramViewSegment::Black { scale: 1.0 },
                DiagramViewSegment::StationBetween {
                    segment: SegmentRef {
                        segment_id,
                        is_reversed: false,
                    },
                },
            ],
            properties: ExtensionProperty::new(),
        }
    }

    #[test]
    fn empty_views_are_valid() {
        assert!(Views::default().validate(&RailwayData::default()).is_ok());
    }

    #[test]
    fn validate_rejects_missing_view() {
        assert_eq!(
            Views::default().validate_diagram_view_settings(
                &RailwayData::default(),
                DiagramViewSettingsId::new(crate::model::id::WeaverailId::new(1))
            ),
            Err(ModelError::ObjectNotFound)
        );
    }

    #[test]
    fn validate_accepts_existing_segment_and_rejects_missing_one() {
        let mut railway = RailwayData::default();
        let start = StationId::new(crate::model::id::WeaverailId::new(1));
        let end = StationId::new(crate::model::id::WeaverailId::new(2));
        let segment_id = LineSegmentId::new(crate::model::id::WeaverailId::new(3));
        railway.add_station(Station::new(start, "梅田")).unwrap();
        railway.add_station(Station::new(end, "大阪")).unwrap();
        railway
            .add_segment(LineSegment::new(segment_id, start, end))
            .unwrap();

        let view_id = DiagramViewSettingsId::new(crate::model::id::WeaverailId::new(4));
        let mut views = Views::default();
        views
            .diagram_views
            .insert(view_id, view_with_segment(view_id, segment_id));
        assert!(views.validate(&railway).is_ok());

        let missing_view_id =
            DiagramViewSettingsId::new(crate::model::id::WeaverailId::new(5));
        let missing_segment = LineSegmentId::new(crate::model::id::WeaverailId::new(99));
        views.diagram_views.insert(
            missing_view_id,
            view_with_segment(missing_view_id, missing_segment),
        );
        assert_eq!(views.validate(&railway), Err(ModelError::ObjectNotFound));
    }

    #[test]
    fn references_to_lists_view_segments() {
        let view_id = DiagramViewSettingsId::new(crate::model::id::WeaverailId::new(4));
        let segment_id = LineSegmentId::new(crate::model::id::WeaverailId::new(3));
        let mut views = Views::default();
        views
            .diagram_views
            .insert(view_id, view_with_segment(view_id, segment_id));

        let refs = views.references_to(ObjectId::from(segment_id));
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].source, ObjectId::from(view_id));
        assert_eq!(refs[0].field, "segments.segment_id");
        assert!(views.references_to(ObjectId::from(view_id)).is_empty());
    }
}
