//! ダイヤグラムのレイアウト計算（駅座標・時刻描画座標）を行うクレート。

use std::collections::HashMap;
use std::fmt::Write;

use weaverail_model::{
    diagram_logical_coord::{DiagramLogicalConvert, DiagramLogicalCoord},
    error::ModelError,
    model::*,
    result_svg::{ResultSvg, ResultSvgTrain},
    result_warp::{ResultWarpCoords, ResultWarpStations},
    result_weft::{NodeType, WeftTempObj},
};

const DEFAULT_BLANK_TIME: Time = Time::new(0, 2, 0);

/// ダイヤグラム上のY座標を求める
pub fn warp_coords(
    root: &WeaverailProject,
    settings_id: DiagramViewSettingsId,
) -> Result<HashMap<LineSegmentId, ResultWarpCoords>, ModelError> {
    let settings = root
        .views
        .diagram_views
        .get(&settings_id)
        .ok_or(ModelError::ObjectNotFound)?;
    let mut result = HashMap::new();
    let mut current_y: f64 = 0.0;
    for segment in &settings.segments {
        match segment {
            DiagramViewSegment::Black { scale } => {
                current_y += DEFAULT_BLANK_TIME.total_second() as f64 * *scale as f64;
            }
            DiagramViewSegment::StationBetween { segment } => {
                let upper_y = current_y;
                let segments = root.railway.get_template_segments(segment.segment_id);
                let time = segments
                    .iter()
                    .max_by(|x, y| x.running_time.cmp(&y.running_time));
                let time = if let Some(time) = time {
                    time.running_time
                } else {
                    DEFAULT_BLANK_TIME
                };
                current_y += time.total_second() as f64;
                let lower_y = current_y;

                result.insert(
                    segment.segment_id,
                    ResultWarpCoords {
                        upper_y,
                        lower_y,
                        segment_id: segment.segment_id,
                        is_reversed: segment.is_reversed,
                    },
                );
            }
        }
    }
    Ok(result)
}

/// 駅座標情報を求める関数
pub fn warp_stations(
    root: &WeaverailProject,
    settings_id: DiagramViewSettingsId,
) -> Result<Vec<ResultWarpStations>, ModelError> {
    let warp = warp_coords(root, settings_id)?;
    let mut result: Vec<ResultWarpStations> = vec![];

    for coord in warp.values() {
        let segment = root
            .railway
            .segments
            .get(&coord.segment_id)
            .ok_or(ModelError::ObjectNotFound)?;

        let start_sta = if coord.is_reversed {
            segment.end_station(&root.railway)?
        } else {
            segment.start_station(&root.railway)?
        };
        if !result.iter().any(|v| v.y_coord == coord.upper_y) {
            result.push(ResultWarpStations {
                y_coord: coord.upper_y,
                station_id: start_sta.id,
                name: start_sta.name.to_string(),
            });
        }

        let end_sta = if coord.is_reversed {
            segment.start_station(&root.railway)?
        } else {
            segment.end_station(&root.railway)?
        };
        if !result.iter().any(|v| v.y_coord == coord.lower_y) {
            result.push(ResultWarpStations {
                y_coord: coord.lower_y,
                station_id: end_sta.id,
                name: end_sta.name.to_string(),
            });
        }
    }

    Ok(result)
}

fn get_coord(
    root: &WeaverailProject,
    coords: &HashMap<LineSegmentId, ResultWarpCoords>,
    segment_id: LineSegmentId,
    station_id: StationId,
) -> Result<f64, ModelError> {
    let segment = root
        .railway
        .segments
        .get(&segment_id)
        .ok_or(ModelError::ObjectNotFound)?;
    let coord = coords.get(&segment_id).ok_or(ModelError::ObjectNotFound)?;

    let mut result = false;
    if segment.start_station(&root.railway)?.id == station_id {
        result = !result;
    }
    if coord.is_reversed {
        result = !result;
    }

    Ok(if result { coord.upper_y } else { coord.lower_y })
}

/// 描画用の線路形状情報を生成する。
///
/// 各列車ごとのノード列から SVG のパスデータを構成する。
pub fn get_svg(
    root: &WeaverailProject,
    timetable_id: TimetableId,
    obj: &WeftTempObj,
    node_array: &[usize],
    times: &[Time],
    coords: &HashMap<LineSegmentId, ResultWarpCoords>,
    settings: DiagramLogicalConvert,
    start_time: Time,
    end_time: Time,
) -> Result<ResultSvg, ModelError> {
    let mut nodes_by_train: HashMap<TrainId, Vec<usize>> = HashMap::new();
    for &actual_index in node_array {
        let train_id = obj.nodes[actual_index].train_id;
        nodes_by_train
            .entry(train_id)
            .or_default()
            .push(actual_index);
    }

    let result: Result<Vec<_>, _> = root
        .railway
        .trains
        .values()
        .filter(|train| train.timetable_id == timetable_id)
        .map(|train| {
            let node_indexes = nodes_by_train
                .get(&train.id)
                .map(|v| v.as_slice())
                .unwrap_or(&[]);

            let mut path = String::with_capacity(node_indexes.len() * 32);

            // 前駅発車時刻〜次駅到着時刻、現在駅到着時刻〜現在駅発車時刻の対
            for window in node_indexes.windows(2) {
                let (bi, ci) = (window[0], window[1]);
                let (before_node, before_time): (&_, _) = (&obj.nodes[bi], times[bi]);
                let (current_node, current_time): (&_, _) = (&obj.nodes[ci], times[ci]);

                if before_time < start_time && current_time < start_time {
                    continue;
                }
                if before_time > end_time && current_time > end_time {
                    break;
                }

                let before_y =
                    get_coord(root, coords, before_node.segment_id, before_node.station_id)?;
                let current_y = get_coord(
                    root,
                    coords,
                    current_node.segment_id,
                    current_node.station_id,
                )?;

                let before_coord = settings.convert(DiagramLogicalCoord::new(
                    before_time.total_second() as f64,
                    before_y,
                ));
                let current_coord = settings.convert(DiagramLogicalCoord::new(
                    current_time.total_second() as f64,
                    current_y,
                ));

                if before_coord == current_coord {
                    continue;
                }

                if path.is_empty() {
                    let _ = write!(
                        path,
                        "M {},{} L {},{}",
                        before_coord.x, before_coord.y, current_coord.x, current_coord.y
                    );
                } else if before_node.node_type == NodeType::Arrival
                    && current_node.node_type == NodeType::Departure
                    && before_y != current_y
                {
                    let _ = write!(path, " M {},{}", current_coord.x, current_coord.y);
                } else {
                    let _ = write!(path, " L {},{}", current_coord.x, current_coord.y);
                }
            }

            Ok(ResultSvgTrain {
                train_id: train.id,
                path_string: path,
            })
        })
        .collect();
    let result = result?;
    let result = result
        .into_iter()
        .filter(|v| !v.path_string.is_empty())
        .collect();

    Ok(ResultSvg { trains: result })
}

#[cfg(test)]
mod tests {
    use super::*;
    use weaverail_model::{
        model::{
            DiagramViewSegment, DiagramViewSettings, SegmentRef, TemplateTrain, TemplateTrainId,
            TemplateTrainSection, TemplateTrainSegment, TemplateTrainSegmentId,
            TemplateTrainStation, TemplateTrainStationId, id::WeaverailId,
            line_segment::LineSegmentId, station::StationId, timetable::Timetable,
        },
        result_weft::{NodeId, WeftNode, WeftStopType, WeftTempObj},
    };

    fn id(v: u32) -> WeaverailId {
        WeaverailId::new(v)
    }

    fn setup_project() -> (WeaverailProject, DiagramViewSettingsId, LineSegmentId) {
        let mut root = WeaverailProject::default();
        let s1 = StationId::new(id(1));
        let s2 = StationId::new(id(2));
        root.railway.add_station(Station::new(s1, "A")).unwrap();
        root.railway.add_station(Station::new(s2, "B")).unwrap();
        let seg = LineSegmentId::new(id(10));
        root.railway
            .add_segment(LineSegment::new(seg, s1, s2))
            .unwrap();

        let settings_id = DiagramViewSettingsId::new(id(20));
        root.views.diagram_views.insert(
            settings_id,
            DiagramViewSettings {
                id: settings_id,
                name: "default".to_string(),
                segments: vec![
                    DiagramViewSegment::Black { scale: 2.0 },
                    DiagramViewSegment::StationBetween {
                        segment: SegmentRef {
                            segment_id: seg,
                            is_reversed: false,
                        },
                    },
                ],
                properties: weaverail_model::model::ExtensionProperty::new(),
            },
        );

        (root, settings_id, seg)
    }

    #[test]
    fn warp_coords_uses_blank_and_segment_running_time() {
        let (mut root, settings_id, seg) = setup_project();
        let mut template = TemplateTrain {
            id: TemplateTrainId::new(id(30)),
            name: "tpl".to_string(),
            start_station: TemplateTrainStation {
                id: TemplateTrainStationId::new(id(31)),
                station_id: StationId::new(id(1)),
                ..Default::default()
            },
            ..Default::default()
        };
        template.segments.push(TemplateTrainSection {
            segment: TemplateTrainSegment {
                id: TemplateTrainSegmentId::new(id(32)),
                segment_id: seg,
                is_reversed: false,
                running_time: Time::new(0, 5, 0),
                ..Default::default()
            },
            station: TemplateTrainStation {
                id: TemplateTrainStationId::new(id(33)),
                station_id: StationId::new(id(2)),
                ..Default::default()
            },
        });
        root.railway.add_template_train(template).unwrap();

        let coords = warp_coords(&root, settings_id).unwrap();
        let coord = coords.get(&seg).unwrap();
        assert_eq!(coord.upper_y, 240.0); // 2min * 2.0 scale
        assert_eq!(coord.lower_y, 540.0); // + 5min
        assert!(!coord.is_reversed);
    }

    #[test]
    fn warp_stations_and_reversed_coords_work() {
        let (mut root, settings_id, seg) = setup_project();
        root.views
            .diagram_views
            .get_mut(&settings_id)
            .unwrap()
            .segments = vec![DiagramViewSegment::StationBetween {
            segment: SegmentRef {
                segment_id: seg,
                is_reversed: true,
            },
        }];

        let mut stations = warp_stations(&root, settings_id).unwrap();
        stations.sort_by(|a, b| a.y_coord.total_cmp(&b.y_coord));
        assert_eq!(stations.len(), 2);
        assert_eq!(stations[0].name, "B");
        assert_eq!(stations[0].y_coord, 0.0);
        assert_eq!(stations[1].name, "A");
        assert_eq!(stations[1].y_coord, 120.0);

        let coords = warp_coords(&root, settings_id).unwrap();
        let y_start = get_coord(&root, &coords, seg, StationId::new(id(1))).unwrap();
        let y_end = get_coord(&root, &coords, seg, StationId::new(id(2))).unwrap();
        assert_eq!(y_start, 120.0);
        assert_eq!(y_end, 0.0);
    }

    #[test]
    fn get_svg_builds_path_and_skips_empty() {
        let (mut root, settings_id, seg) = setup_project();
        root.views
            .diagram_views
            .get_mut(&settings_id)
            .unwrap()
            .segments = vec![DiagramViewSegment::StationBetween {
            segment: SegmentRef {
                segment_id: seg,
                is_reversed: false,
            },
        }];

        let timetable = Timetable::new(TimetableId::new(id(40)), "tt");

        root.railway.add_timetable(timetable.clone()).unwrap();
        let mut train = Train::new(TrainId::new(id(50)), timetable.id);
        train.name = "T1".to_string();
        root.railway.add_train(train.clone()).unwrap();

        let mut obj = WeftTempObj::default();
        obj.nodes.push(WeftNode {
            node_id: NodeId::new(0),
            station_id: StationId::new(id(1)),
            train_id: train.id,
            segment_id: seg,
            track_id: TrackId::new(id(0)),
            stop_type: WeftStopType::Stop,
            edges: std::default::Default::default(),
            node_type: NodeType::Departure,
        });
        obj.nodes.push(WeftNode {
            node_id: NodeId::new(1),
            station_id: StationId::new(id(2)),
            train_id: train.id,
            segment_id: seg,
            track_id: TrackId::new(id(0)),
            stop_type: WeftStopType::Stop,
            edges: std::default::Default::default(),
            node_type: NodeType::Arrival,
        });

        let coords = warp_coords(&root, settings_id).unwrap();
        let svg = get_svg(
            &root,
            timetable.id,
            &obj,
            &[0, 1],
            &[Time::new(0, 0, 0), Time::new(0, 2, 0)],
            &coords,
            DiagramLogicalConvert {
                scale_x: 1.0,
                scale_y: 1.0,
                offset_x: 0.0,
                offset_y: 0.0,
            },
            Time::new(0, 0, 0),
            Time::new(1, 0, 0),
        )
        .unwrap();
        assert_eq!(svg.trains.len(), 1);
        assert!(svg.trains[0].path_string.contains("M 0,0 L 120,120"));

        // outside range produces no train path
        let empty = get_svg(
            &root,
            timetable.id,
            &obj,
            &[0, 1],
            &[Time::new(2, 0, 0), Time::new(2, 1, 0)],
            &coords,
            DiagramLogicalConvert::default(),
            Time::new(0, 0, 0),
            Time::new(1, 0, 0),
        )
        .unwrap();
        assert!(empty.trains.is_empty());
    }

    #[test]
    fn missing_settings_returns_error() {
        let root = WeaverailProject::default();
        let err = warp_coords(&root, DiagramViewSettingsId::new(id(99))).unwrap_err();
        assert_eq!(err, ModelError::ObjectNotFound);
    }
}
