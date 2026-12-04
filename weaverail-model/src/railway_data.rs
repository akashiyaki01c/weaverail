//! 鉄道・運行に関するドメインデータ。

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::{
    error::ModelError,
    identity::{ObjectId, ObjectReference},
    model::{
        HeadwaySettings, Line, LineId, LineSegment, LineSegmentId, Station, StationId,
        TemplateTrain, TemplateTrainId, Timetable, TimetableId, Track, TrackId, Train, TrainId,
        TrainType, TrainTypeId,
    },
};

/// 鉄道・運行に関するドメインデータ
///
/// 駅、路線、列車などの実体を保持する
/// 表示設定や GUI の状態は [`crate::views::Views`] 側で扱う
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
pub struct RailwayData {
    /// 駅の集合
    pub stations: IndexMap<StationId, Station>,
    /// 番線の集合
    pub tracks: IndexMap<TrackId, Track>,
    /// 駅間の集合
    pub segments: IndexMap<LineSegmentId, LineSegment>,
    /// 路線の集合
    pub lines: IndexMap<LineId, Line>,
    /// 列車種別の集合
    pub train_types: IndexMap<TrainTypeId, TrainType>,
    /// テンプレート列車の集合
    pub template_trains: IndexMap<TemplateTrainId, TemplateTrain>,
    /// 時刻表の集合
    pub timetables: IndexMap<TimetableId, Timetable>,
    /// 列車の集合
    pub trains: IndexMap<TrainId, Train>,
    /// 運転時隔の既定値・駅別既定値・駅別固有値
    #[serde(default)]
    pub headway: HeadwaySettings,
}

impl RailwayData {
    /// ドメインデータの不変条件を検証する。
    pub fn validate(&self) -> Result<(), ModelError> {
        for id in self.stations.keys() {
            self.validate_station(*id)?;
        }
        for id in self.tracks.keys() {
            self.validate_track(*id)?;
        }
        for id in self.segments.keys() {
            self.validate_segment(*id)?;
        }
        for id in self.lines.keys() {
            self.validate_line(*id)?;
        }
        for id in self.train_types.keys() {
            self.validate_train_type(*id)?;
        }
        for id in self.template_trains.keys() {
            self.validate_template_train(*id)?;
        }
        for id in self.timetables.keys() {
            self.validate_timetable(*id)?;
        }
        for id in self.trains.keys() {
            self.validate_train(*id)?;
        }
        self.validate_headway()?;
        Ok(())
    }

    /// 運転時隔設定の参照先が存在するかを検証する。
    pub fn validate_headway(&self) -> Result<(), ModelError> {
        for station_id in self.headway.station_defaults.keys() {
            self.stations
                .get(station_id)
                .ok_or(ModelError::ObjectNotFound)?;
        }
        for (station_id, rules) in &self.headway.station_rules {
            self.stations
                .get(station_id)
                .ok_or(ModelError::ObjectNotFound)?;
            for rule in rules {
                for segment_id in [rule.preceding_segment_id, rule.following_segment_id]
                    .into_iter()
                    .flatten()
                {
                    self.segments
                        .get(&segment_id)
                        .ok_or(ModelError::ObjectNotFound)?;
                }
                for track_id in [rule.preceding_track_id, rule.following_track_id]
                    .into_iter()
                    .flatten()
                {
                    self.tracks
                        .get(&track_id)
                        .ok_or(ModelError::ObjectNotFound)?;
                }
            }
        }
        Ok(())
    }

    /// 指定されたオブジェクトを参照している参照を列挙する。
    /// 初期実装では Reverse Index を作らず、全オブジェクトを逐次走査する。
    pub fn references_to(&self, target: ObjectId) -> Vec<ObjectReference> {
        let mut found = Vec::new();
        let mut push = |source: ObjectId, target_object: ObjectId, field: &'static str| {
            if target_object == target {
                found.push(ObjectReference::new(source, target_object, field));
            }
        };

        for (id, track) in &self.tracks {
            push(
                ObjectId::from(*id),
                ObjectId::from(track.station_id),
                "station_id",
            );
        }
        for (id, segment) in &self.segments {
            push(
                ObjectId::from(*id),
                ObjectId::from(segment.start_station),
                "start_station",
            );
            push(
                ObjectId::from(*id),
                ObjectId::from(segment.end_station),
                "end_station",
            );
        }
        for (id, line) in &self.lines {
            for segment in &line.segments {
                push(
                    ObjectId::from(*id),
                    ObjectId::from(segment.segment_id),
                    "segments.segment_id",
                );
            }
        }
        for (id, template_train) in &self.template_trains {
            let source = ObjectId::from(*id);
            push(
                source,
                ObjectId::from(template_train.train_type_id),
                "train_type_id",
            );
            push(
                source,
                ObjectId::from(template_train.start_station.station_id),
                "start_station.station_id",
            );
            push(
                source,
                ObjectId::from(template_train.start_station.track_id),
                "start_station.track_id",
            );
            for section in &template_train.segments {
                push(
                    source,
                    ObjectId::from(section.segment.id),
                    "segments.segment.id",
                );
                push(
                    source,
                    ObjectId::from(section.segment.segment_id),
                    "segments.segment.segment_id",
                );
                push(
                    source,
                    ObjectId::from(section.station.station_id),
                    "segments.station.station_id",
                );
                push(
                    source,
                    ObjectId::from(section.station.track_id),
                    "segments.station.track_id",
                );
            }
        }
        for (id, timetable) in &self.timetables {
            let source = ObjectId::from(*id);
            for segment_id in timetable.segment_train_orders.keys() {
                push(
                    source,
                    ObjectId::from(*segment_id),
                    "segment_train_orders.segment_id",
                );
            }
            for order in timetable.segment_train_orders.values() {
                for directions in [&order.prograde, &order.retrograde] {
                    push(
                        source,
                        ObjectId::from(directions.segment_id),
                        "segment_train_orders.order.segment_id",
                    );
                    for train_id in &directions.order {
                        push(
                            source,
                            ObjectId::from(*train_id),
                            "segment_train_orders.order.train_id",
                        );
                    }
                }
            }
        }
        for (id, train) in &self.trains {
            let source = ObjectId::from(*id);
            push(source, ObjectId::from(train.timetable_id), "timetable_id");
            for segment in &train.template_segments {
                push(
                    source,
                    ObjectId::from(segment.template_train_id),
                    "template_segments.template_train_id",
                );
                push(
                    source,
                    ObjectId::from(segment.start_station_id),
                    "template_segments.start_station_id",
                );
                push(
                    source,
                    ObjectId::from(segment.end_station_id),
                    "template_segments.end_station_id",
                );
            }
        }

        found
    }

    /// 指定されたオブジェクトが参照されているかを確認する。
    pub fn is_referenced(&self, target: ObjectId) -> bool {
        !self.references_to(target).is_empty()
    }

    /// 指定オブジェクトが参照されている場合にエラーを返す
    pub fn ensure_not_referenced(&self, target: ObjectId) -> Result<(), ModelError> {
        if self.is_referenced(target) {
            return Err(ModelError::ExternalReferenced);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::id::WeaverailId;
    use crate::model::{HeadwayKind, HeadwayRule, StopPattern, time::Time};

    #[test]
    fn references_to_track_station() {
        let mut data = RailwayData::default();
        let station_id = StationId::new(WeaverailId::new(1));
        let track_id = TrackId::new(WeaverailId::new(2));
        data.tracks.insert(
            track_id,
            Track {
                id: track_id,
                station_id,
                ..Default::default()
            },
        );

        let refs = data.references_to(ObjectId::from(station_id));
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].source, ObjectId::from(track_id));
        assert_eq!(refs[0].field, "station_id");
    }

    #[test]
    fn validate_empty_data() {
        assert!(RailwayData::default().validate().is_ok());
    }

    #[test]
    fn validate_headway_rejects_missing_station() {
        let mut data = RailwayData::default();
        let station_id = StationId::new(WeaverailId::new(1));
        data.headway
            .set_station_defaults(station_id, Default::default());

        assert_eq!(data.validate_headway(), Err(ModelError::ObjectNotFound));
    }

    #[test]
    fn validate_headway_accepts_existing_references() {
        let mut data = RailwayData::default();
        let station_id = StationId::new(WeaverailId::new(1));
        let track_id = TrackId::new(WeaverailId::new(2));
        let segment_id = LineSegmentId::new(WeaverailId::new(3));
        data.stations.insert(
            station_id,
            Station {
                id: station_id,
                ..Default::default()
            },
        );
        data.tracks.insert(
            track_id,
            Track {
                id: track_id,
                station_id,
                ..Default::default()
            },
        );
        data.segments.insert(
            segment_id,
            LineSegment {
                id: segment_id,
                start_station: station_id,
                end_station: station_id,
                ..Default::default()
            },
        );
        data.headway.set_rule(
            station_id,
            HeadwayRule {
                kind: HeadwayKind::ArrivalArrival,
                stop_pattern: Some(StopPattern::StopStop),
                preceding_segment_id: Some(segment_id),
                following_segment_id: Some(segment_id),
                preceding_track_id: Some(track_id),
                following_track_id: Some(track_id),
                interval: Time::new(0, 2, 0),
            },
        );

        assert!(data.validate_headway().is_ok());
    }
}
