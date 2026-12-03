//! 駅ごとの列車イベントを基準に時隔エッジを生成するモジュール。
//!
//! 駅に到着する列車・駅から出発する列車を、テンプレート列車の基準時刻から
//! 求めた名目時刻順に並べ、次の 3 種類の時隔を適用する。
//!
//! - 別番線の到着同士（着々 / 着通 / 通着）
//! - 別番線の出発同士（発々 / 発通 / 通発）
//! - 同一番線の出発→到着（着発 / 着通 / 通発 / 通通）
//!
//! 実際の時隔値は [`HeadwaySettings`] の Cascade（駅固有ルール → 駅既定値 →
//! 全体既定値）で解決する。折り返し時隔・単線時隔は仕様のみ定義し、
//! グラフ生成への適用は現時点では保留している。

use rustc_hash::FxHashMap;
use weaverail_model::{
    error::ModelError,
    model::*,
    result_weft::{LookupNodeKey, NodeType, WeftStopType, WeftTempObj},
};

use crate::make_node::{HeadwayContext, HeadwayEdgeRule};

/// 駅で発生する 1 つの到着・出発イベント。
#[derive(Clone, Debug)]
struct StationEvent {
    /// `WeftTempObj::nodes` 内のインデックス
    node_index: usize,
    /// 対象列車
    train_id: TrainId,
    /// 駅 ID
    station_id: StationId,
    /// 到着時は進入駅間、出発時は進出駅間
    segment_id: LineSegmentId,
    /// 対象番線
    track_id: TrackId,
    /// 到着 / 出発
    node_type: NodeType,
    /// 停車 / 通過
    stop_type: WeftStopType,
    /// テンプレート列車から求めた名目時刻
    nominal_time: Time,
}

impl StationEvent {
    /// このイベントで列車が停車するか。
    fn stops(&self) -> bool {
        matches!(self.stop_type, WeftStopType::Stop)
    }
}

/// 駅単位の時隔エッジを生成する既定ルール。
#[derive(Clone, Copy, Debug, Default)]
pub struct StationHeadwayRule;

impl HeadwayEdgeRule for StationHeadwayRule {
    fn id(&self) -> &'static str {
        "headway.station"
    }

    fn apply(&self, ctx: &HeadwayContext<'_>, tmp_obj: &mut WeftTempObj) -> Result<(), ModelError> {
        let events = collect_station_events(ctx.project, ctx.timetable, tmp_obj)?;
        let mut events_by_station: FxHashMap<StationId, Vec<StationEvent>> = FxHashMap::default();
        for event in events {
            events_by_station
                .entry(event.station_id)
                .or_default()
                .push(event);
        }

        for (station_id, events) in events_by_station {
            apply_station_headway(ctx, station_id, &events, tmp_obj)?;
        }

        Ok(())
    }
}

/// 対象時刻表の列車から、駅ごとの到着・出発イベントを収集する。
fn collect_station_events(
    project: &WeaverailProject,
    timetable: &Timetable,
    tmp_obj: &WeftTempObj,
) -> Result<Vec<StationEvent>, ModelError> {
    let mut events = Vec::new();

    for train in project
        .railway
        .trains
        .values()
        .filter(|train| train.timetable_id == timetable.id)
    {
        let mut last_arrival_time: Option<Time> = None;

        for template_segment in &train.template_segments {
            let template_train = project
                .railway
                .template_trains
                .get(&template_segment.template_train_id)
                .ok_or(ModelError::ObjectNotFound)?;

            for (start, segment, end) in template_train.get_filtered_segment_iter(
                template_segment.start_station_id,
                template_segment.end_station_id,
            )? {
                // 最初の発車は列車の始発時刻、以降は直前の到着時刻に停車時分を加える。
                let departure_time = match last_arrival_time {
                    Some(arrival_time) => arrival_time + stop_duration(&start.stop_time),
                    None => train.start_departure_time,
                };

                events.push(StationEvent {
                    node_index: lookup_node(
                        tmp_obj,
                        train.id,
                        segment.segment_id,
                        NodeType::Departure,
                    )?,
                    train_id: train.id,
                    station_id: start.station_id,
                    segment_id: segment.segment_id,
                    track_id: start.track_id,
                    node_type: NodeType::Departure,
                    stop_type: to_weft_stop_type(&start.stop_time),
                    nominal_time: departure_time,
                });

                let arrival_time = departure_time + segment.running_time;
                events.push(StationEvent {
                    node_index: lookup_node(
                        tmp_obj,
                        train.id,
                        segment.segment_id,
                        NodeType::Arrival,
                    )?,
                    train_id: train.id,
                    station_id: end.station_id,
                    segment_id: segment.segment_id,
                    track_id: end.track_id,
                    node_type: NodeType::Arrival,
                    stop_type: to_weft_stop_type(&end.stop_time),
                    nominal_time: arrival_time,
                });

                last_arrival_time = Some(arrival_time);
            }
        }
    }

    Ok(events)
}

/// ノード検索キーからノード配列インデックスを取得する。
fn lookup_node(
    tmp_obj: &WeftTempObj,
    train_id: TrainId,
    segment_id: LineSegmentId,
    node_type: NodeType,
) -> Result<usize, ModelError> {
    tmp_obj
        .lookup
        .get(&LookupNodeKey::new(train_id, segment_id, node_type))
        .copied()
        .ok_or(ModelError::ObjectNotFound)
}

/// 駅 1 つ分の時隔エッジを追加する。
fn apply_station_headway(
    ctx: &HeadwayContext<'_>,
    station_id: StationId,
    events: &[StationEvent],
    tmp_obj: &mut WeftTempObj,
) -> Result<(), ModelError> {
    let settings = &ctx.project.railway.headway;
    let mut sorted_events = events.to_vec();
    sorted_events.sort_by_key(|event| (event.nominal_time, event.node_index));

    // 別番線の到着同士。
    let arrivals: Vec<&StationEvent> = sorted_events
        .iter()
        .filter(|event| event.node_type == NodeType::Arrival)
        .collect();
    for pair in arrivals.windows(2) {
        let preceding = pair[0];
        let following = pair[1];
        if preceding.train_id == following.train_id || preceding.track_id == following.track_id {
            continue;
        }

        let condition = make_condition(HeadwayKind::ArrivalArrival, preceding, following);
        if let Some(interval) = settings.resolve(station_id, &condition) {
            add_edge(
                tmp_obj,
                preceding.node_index,
                following.node_index,
                interval,
            );
        }
    }

    // 別番線の出発同士。
    let departures: Vec<&StationEvent> = sorted_events
        .iter()
        .filter(|event| event.node_type == NodeType::Departure)
        .collect();
    for pair in departures.windows(2) {
        let preceding = pair[0];
        let following = pair[1];
        if preceding.train_id == following.train_id || preceding.track_id == following.track_id {
            continue;
        }

        let condition = make_condition(HeadwayKind::DepartureDeparture, preceding, following);
        if let Some(interval) = settings.resolve(station_id, &condition) {
            add_edge(
                tmp_obj,
                preceding.node_index,
                following.node_index,
                interval,
            );
        }
    }

    // 同一番線の出発→到着。前列車が番線を進出したあと、次列車が同じ番線に
    // 進入するまでの時隔を表す。同一列車の折り返しは折り返し時隔の対象であり、
    // 現時点ではグラフ生成に適用しない。
    let mut events_by_track: FxHashMap<TrackId, Vec<&StationEvent>> = FxHashMap::default();
    for event in &sorted_events {
        events_by_track
            .entry(event.track_id)
            .or_default()
            .push(event);
    }
    for track_events in events_by_track.values() {
        for pair in track_events.windows(2) {
            let preceding = pair[0];
            let following = pair[1];
            if preceding.train_id == following.train_id
                || preceding.node_type != NodeType::Departure
                || following.node_type != NodeType::Arrival
            {
                continue;
            }

            let condition = make_condition(HeadwayKind::ArrivalDeparture, preceding, following);
            if let Some(interval) = settings.resolve(station_id, &condition) {
                add_edge(
                    tmp_obj,
                    preceding.node_index,
                    following.node_index,
                    interval,
                );
            }
        }
    }

    Ok(())
}

/// イベントの組み合わせから時隔解決用の条件を作る。
fn make_condition(
    kind: HeadwayKind,
    preceding: &StationEvent,
    following: &StationEvent,
) -> HeadwayCondition {
    HeadwayCondition {
        kind,
        stop_pattern: StopPattern::from_flags(preceding.stops(), following.stops()),
        preceding_segment_id: Some(preceding.segment_id),
        following_segment_id: Some(following.segment_id),
        preceding_track_id: Some(preceding.track_id),
        following_track_id: Some(following.track_id),
    }
}

/// エッジを追加する。既に同じ向きのエッジがある場合は時隔を大きい方へ更新する。
fn add_edge(tmp_obj: &mut WeftTempObj, from_index: usize, to_index: usize, interval: Time) {
    let to_node_id = tmp_obj.nodes[to_index].node_id;
    let edges = &mut tmp_obj.nodes[from_index].edges;
    if let Some(existing) = edges.iter_mut().find(|(node_id, _)| *node_id == to_node_id) {
        if existing.1 < interval {
            existing.1 = interval;
        }
    } else {
        edges.push((to_node_id, interval));
    }
}

/// 停車時分を返す。通過の場合は 0 分。
fn stop_duration(stop_type: &StopType) -> Time {
    match stop_type {
        StopType::Stop(time) => *time,
        StopType::Pass => Time::new(0, 0, 0),
    }
}

/// モデルの停車種別をグラフの停車種別に変換する。
fn to_weft_stop_type(stop_type: &StopType) -> WeftStopType {
    match stop_type {
        StopType::Stop(_) => WeftStopType::Stop,
        StopType::Pass => WeftStopType::Pass,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smallvec::SmallVec;
    use weaverail_model::model::id::WeaverailId;
    use weaverail_model::result_weft::{NodeId, WeftNode};

    fn station_id(value: u32) -> StationId {
        StationId::new(WeaverailId::new(value))
    }

    fn segment_id(value: u32) -> LineSegmentId {
        LineSegmentId::new(WeaverailId::new(value))
    }

    fn track_id(value: u32) -> TrackId {
        TrackId::new(WeaverailId::new(value))
    }

    fn train_id(value: u32) -> TrainId {
        TrainId::new(WeaverailId::new(value))
    }

    fn event(
        node_index: usize,
        train: u32,
        station: StationId,
        segment: u32,
        track: u32,
        node_type: NodeType,
        stop_type: WeftStopType,
        nominal_time: Time,
    ) -> StationEvent {
        StationEvent {
            node_index,
            train_id: train_id(train),
            station_id: station,
            segment_id: segment_id(segment),
            track_id: track_id(track),
            node_type,
            stop_type,
            nominal_time,
        }
    }

    fn tmp_obj(events: &[StationEvent]) -> WeftTempObj {
        let nodes = events
            .iter()
            .enumerate()
            .map(|(index, event)| WeftNode {
                node_id: NodeId::new(index),
                station_id: event.station_id,
                train_id: event.train_id,
                segment_id: event.segment_id,
                track_id: event.track_id,
                stop_type: event.stop_type.clone(),
                edges: SmallVec::new(),
                node_type: event.node_type,
            })
            .collect();
        WeftTempObj {
            nodes,
            lookup: FxHashMap::default(),
        }
    }

    fn edge_interval(tmp: &WeftTempObj, from: usize, to: usize) -> Option<Time> {
        let target = tmp.nodes[to].node_id;
        tmp.nodes[from]
            .edges
            .iter()
            .find(|(node_id, _)| *node_id == target)
            .map(|(_, interval)| *interval)
    }

    fn apply(
        project: &WeaverailProject,
        station: StationId,
        events: &[StationEvent],
    ) -> WeftTempObj {
        let timetable = Timetable::default();
        let ctx = HeadwayContext {
            project,
            timetable: &timetable,
        };
        let mut tmp = tmp_obj(events);
        apply_station_headway(&ctx, station, events, &mut tmp).unwrap();
        tmp
    }

    #[test]
    fn arrival_arrival_applies_between_different_tracks() {
        let station = station_id(1);
        let events = vec![
            event(
                0,
                1,
                station,
                10,
                1,
                NodeType::Arrival,
                WeftStopType::Stop,
                Time::new(12, 0, 0),
            ),
            event(
                1,
                2,
                station,
                11,
                2,
                NodeType::Arrival,
                WeftStopType::Stop,
                Time::new(12, 2, 0),
            ),
        ];
        let tmp = apply(&WeaverailProject::default(), station, &events);
        assert_eq!(edge_interval(&tmp, 0, 1), Some(default_headway()));
    }

    #[test]
    fn arrival_arrival_skips_same_track() {
        let station = station_id(1);
        let events = vec![
            event(
                0,
                1,
                station,
                10,
                1,
                NodeType::Arrival,
                WeftStopType::Stop,
                Time::new(12, 0, 0),
            ),
            event(
                1,
                2,
                station,
                11,
                1,
                NodeType::Arrival,
                WeftStopType::Stop,
                Time::new(12, 2, 0),
            ),
        ];
        let tmp = apply(&WeaverailProject::default(), station, &events);
        assert_eq!(edge_interval(&tmp, 0, 1), None);
    }

    #[test]
    fn arrival_arrival_skips_pass_pass() {
        let station = station_id(1);
        let events = vec![
            event(
                0,
                1,
                station,
                10,
                1,
                NodeType::Arrival,
                WeftStopType::Pass,
                Time::new(12, 0, 0),
            ),
            event(
                1,
                2,
                station,
                11,
                2,
                NodeType::Arrival,
                WeftStopType::Pass,
                Time::new(12, 2, 0),
            ),
        ];
        let tmp = apply(&WeaverailProject::default(), station, &events);
        assert_eq!(edge_interval(&tmp, 0, 1), None);
    }

    #[test]
    fn departure_departure_applies_between_different_tracks() {
        let station = station_id(1);
        let events = vec![
            event(
                0,
                1,
                station,
                10,
                1,
                NodeType::Departure,
                WeftStopType::Stop,
                Time::new(12, 0, 0),
            ),
            event(
                1,
                2,
                station,
                11,
                2,
                NodeType::Departure,
                WeftStopType::Stop,
                Time::new(12, 2, 0),
            ),
        ];
        let tmp = apply(&WeaverailProject::default(), station, &events);
        assert_eq!(edge_interval(&tmp, 0, 1), Some(default_headway()));
    }

    #[test]
    fn same_track_connects_departure_to_arrival() {
        let station = station_id(1);
        let events = vec![
            event(
                0,
                1,
                station,
                10,
                1,
                NodeType::Departure,
                WeftStopType::Stop,
                Time::new(12, 0, 0),
            ),
            event(
                1,
                2,
                station,
                11,
                1,
                NodeType::Arrival,
                WeftStopType::Stop,
                Time::new(12, 2, 0),
            ),
        ];
        let tmp = apply(&WeaverailProject::default(), station, &events);
        assert_eq!(edge_interval(&tmp, 0, 1), Some(default_headway()));
    }

    #[test]
    fn same_track_does_not_connect_arrival_to_departure() {
        let station = station_id(1);
        let events = vec![
            event(
                0,
                1,
                station,
                10,
                1,
                NodeType::Arrival,
                WeftStopType::Stop,
                Time::new(12, 0, 0),
            ),
            event(
                1,
                2,
                station,
                11,
                1,
                NodeType::Departure,
                WeftStopType::Stop,
                Time::new(12, 2, 0),
            ),
        ];
        let tmp = apply(&WeaverailProject::default(), station, &events);
        assert_eq!(edge_interval(&tmp, 0, 1), None);
    }

    #[test]
    fn station_rule_overrides_defaults() {
        let station = station_id(1);
        let mut project = WeaverailProject::default();
        project.railway.headway.set_rule(
            station,
            HeadwayRule {
                kind: HeadwayKind::ArrivalArrival,
                stop_pattern: Some(StopPattern::StopStop),
                preceding_segment_id: Some(segment_id(10)),
                following_segment_id: Some(segment_id(11)),
                preceding_track_id: Some(track_id(1)),
                following_track_id: Some(track_id(2)),
                interval: Time::new(0, 4, 0),
            },
        );

        let events = vec![
            event(
                0,
                1,
                station,
                10,
                1,
                NodeType::Arrival,
                WeftStopType::Stop,
                Time::new(12, 0, 0),
            ),
            event(
                1,
                2,
                station,
                11,
                2,
                NodeType::Arrival,
                WeftStopType::Stop,
                Time::new(12, 2, 0),
            ),
        ];
        let tmp = apply(&project, station, &events);
        assert_eq!(edge_interval(&tmp, 0, 1), Some(Time::new(0, 4, 0)));
    }

    #[test]
    fn larger_interval_wins_when_edge_already_exists() {
        let mut tmp = tmp_obj(&[]);
        tmp.nodes.push(WeftNode {
            node_id: NodeId::new(0),
            edges: SmallVec::new(),
            ..Default::default()
        });
        tmp.nodes.push(WeftNode {
            node_id: NodeId::new(1),
            ..Default::default()
        });

        add_edge(&mut tmp, 0, 1, Time::new(0, 3, 0));
        add_edge(&mut tmp, 0, 1, Time::new(0, 2, 0));
        assert_eq!(edge_interval(&tmp, 0, 1), Some(Time::new(0, 3, 0)));

        add_edge(&mut tmp, 0, 1, Time::new(0, 4, 0));
        assert_eq!(edge_interval(&tmp, 0, 1), Some(Time::new(0, 4, 0)));
    }
}
