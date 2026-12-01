//! # make_node
//!
//! 列車時刻ノードを生成し、有向グラフを構築するモジュール(`make_node`モジュールよりも最適化を行っている)
//!
//! グラフのデータ定義は、`weverail_model::result_weft`モジュールにある

use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use weaverail_model::error::ModelError;
use weaverail_model::result_weft::WeftStopType;
use weaverail_model::{
    model::*,
    result_weft::{LookupNodeKey, NodeId, NodeType, WeftNode, WeftTempObj},
};

/// 時隔エッジ生成時の参照情報
pub struct HeadwayContext<'a> {
    /// 対象プロジェクト
    pub project: &'a WeaverailProject,
    /// 対象時刻表
    pub timetable: &'a Timetable,
}

/// 時隔エッジを追加するルール
pub trait HeadwayEdgeRule: Send + Sync {
    /// ルール ID
    fn id(&self) -> &'static str;
    /// 時隔エッジを追加する
    fn apply(&self, ctx: &HeadwayContext<'_>, tmp_obj: &mut WeftTempObj) -> Result<(), ModelError>;
}

/// 同一方向の列車順序に基づく時隔エッジルール
pub struct SequenceHeadwayRule {
    id: &'static str,
    node_type: NodeType,
    interval: Time,
}

impl SequenceHeadwayRule {
    /// 列車順序ベースの時隔エッジルールを作成する
    pub const fn new(id: &'static str, node_type: NodeType, interval: Time) -> Self {
        Self {
            id,
            node_type,
            interval,
        }
    }
}

impl HeadwayEdgeRule for SequenceHeadwayRule {
    fn id(&self) -> &'static str {
        self.id
    }

    fn apply(&self, ctx: &HeadwayContext<'_>, tmp_obj: &mut WeftTempObj) -> Result<(), ModelError> {
        for orders in ctx.timetable.segment_train_orders.values() {
            for direction in [&orders.prograde, &orders.retrograde] {
                connect_sequence_edge(
                    direction.segment_id,
                    &direction.order,
                    self.node_type,
                    self.interval,
                    tmp_obj,
                )?;
            }
        }
        Ok(())
    }
}

/// 既定の時隔エッジルールを返す
pub fn default_headway_rules() -> Vec<Box<dyn HeadwayEdgeRule>> {
    vec![
        Box::new(SequenceHeadwayRule::new(
            "headway.departure_departure",
            NodeType::Departure,
            Time::new(0, 2, 0),
        )),
        Box::new(SequenceHeadwayRule::new(
            "headway.arrival_arrival",
            NodeType::Arrival,
            Time::new(0, 2, 0),
        )),
    ]
}

/// 一意のIDを生成する簡易的な構造体
struct NumberIssuer {
    /// 現在発行済の最大番号
    current: usize,
}
impl NumberIssuer {
    pub fn new() -> Self {
        Self { current: 0 }
    }

    pub fn next(&mut self) -> NodeId {
        let result = NodeId::new(self.current);
        self.current += 1;
        result
    }
}

/// 有向グラフのノードを生成する関数
///
/// 既定の時隔エッジルールを適用して、連続配列を持つ [`WeftTempObj`] を構築する
pub fn make_node(
    root: &WeaverailProject,
    timetable_id: TimetableId,
) -> Result<WeftTempObj, ModelError> {
    make_node_with_headway_rules(root, timetable_id, &default_headway_rules())
}

/// 有向グラフのノードを生成し、指定した時隔エッジルールを適用する関数
///
/// 既定ルールに追加の時隔エッジを加えたい場合は、[`default_headway_rules`] の結果に
/// ルールを追加して渡す
pub fn make_node_with_headway_rules(
    root: &WeaverailProject,
    timetable_id: TimetableId,
    headway_rules: &[Box<dyn HeadwayEdgeRule>],
) -> Result<WeftTempObj, ModelError> {
    let mut number_issuer = NumberIssuer::new();
    let timetable = root
        .railway
        .timetables
        .get(&timetable_id)
        .ok_or(ModelError::ObjectNotFound)?;
    let trains: Vec<&Train> = root
        .railway
        .trains
        .values()
        .filter(|train| train.timetable_id == timetable_id)
        .collect();

    let mut result = WeftTempObj {
        nodes: Vec::with_capacity(trains.len() * 100),
        lookup: FxHashMap::default(),
    };

    // add root node
    {
        let root_node = WeftNode {
            node_id: number_issuer.next(),
            station_id: StationId::default(),
            train_id: TrainId::default(),
            segment_id: LineSegmentId::default(),
            edges: SmallVec::new(),
            node_type: NodeType::Root,
            stop_type: WeftStopType::Pass,
        };
        result.nodes.push(root_node);
    }

    // add node
    for train in trains {
        add_train_node(root, train, &mut number_issuer, &mut result)?;
    }

    result.lookup.shrink_to(result.nodes.len());
    for i in 0..result.nodes.len() {
        let node = &result.nodes[i];
        result.lookup.insert(
            LookupNodeKey::new(node.train_id, node.segment_id, node.node_type),
            i,
        );
    }
    apply_headway_rules(root, timetable, &mut result, headway_rules)?;

    Ok(result)
}

/// 指定した時隔エッジルールを適用する
pub fn apply_headway_rules(
    project: &WeaverailProject,
    timetable: &Timetable,
    tmp_obj: &mut WeftTempObj,
    rules: &[Box<dyn HeadwayEdgeRule>],
) -> Result<(), ModelError> {
    let ctx = HeadwayContext { project, timetable };
    for rule in rules {
        rule.apply(&ctx, tmp_obj)?;
    }
    Ok(())
}

/// 1つの列車の時刻ノードを生成する関数
fn add_train_node(
    project: &WeaverailProject,
    train: &Train,
    issuer: &mut NumberIssuer,
    tmp_obj: &mut WeftTempObj,
) -> Result<(), ModelError> {
    let mut before_node_index: usize = 0;
    let root_node_id: NodeId = tmp_obj
        .nodes
        .get(before_node_index)
        .ok_or(ModelError::ObjectNotFound)?
        .node_id;

    for template_segment in &train.template_segments {
        let template_train = project
            .railway.template_trains
            .get(&template_segment.template_train_id)
            .ok_or(ModelError::ObjectNotFound)?;
        for (start, template_segment, end) in template_train.get_filtered_segment_iter(
            template_segment.start_station_id,
            template_segment.end_station_id,
        )? {
            let departure_node = WeftNode {
                node_id: issuer.next(),
                station_id: start.station_id,
                train_id: train.id,
                segment_id: template_segment.segment_id,
                edges: SmallVec::new(),
                node_type: NodeType::Departure,
                stop_type: match start.stop_time {
                    StopType::Stop(_) => WeftStopType::Stop,
                    StopType::Pass => WeftStopType::Pass,
                },
            };
            match start.stop_time {
                weaverail_model::model::template_train::StopType::Stop(time) => {
                    if tmp_obj
                        .nodes
                        .get(before_node_index)
                        .ok_or(ModelError::ObjectNotFound)?
                        .node_id
                        == root_node_id
                    {
                        tmp_obj.nodes[before_node_index]
                            .edges
                            .push((departure_node.node_id, train.start_departure_time))
                    } else {
                        tmp_obj.nodes[before_node_index]
                            .edges
                            .push((departure_node.node_id, time))
                    }
                }
                weaverail_model::model::template_train::StopType::Pass => tmp_obj.nodes
                    [before_node_index]
                    .edges
                    .push((departure_node.node_id, Time::new(0, 0, 0))),
            }
            tmp_obj.nodes.push(departure_node);
            before_node_index = tmp_obj.nodes.len() - 1;

            let arrival_node = WeftNode {
                node_id: issuer.next(),
                station_id: end.station_id,
                train_id: train.id,
                segment_id: template_segment.segment_id,
                edges: SmallVec::new(),
                node_type: NodeType::Arrival,
                stop_type: match end.stop_time {
                    StopType::Stop(_) => WeftStopType::Stop,
                    StopType::Pass => WeftStopType::Pass,
                },
            };
            tmp_obj.nodes[before_node_index]
                .edges
                .push((arrival_node.node_id, template_segment.running_time));

            tmp_obj.nodes.push(arrival_node);
            before_node_index = tmp_obj.nodes.len() - 1;
        }
    }

    Ok(())
}

/// 同一方向の列車順序に基づいて時隔エッジを追加する
pub fn connect_sequence_edge(
    segment_id: LineSegmentId,
    order: &[TrainId],
    node_type: NodeType,
    interval: Time,
    tmp_obj: &mut WeftTempObj,
) -> Result<(), ModelError> {
    for train_ids in order.windows(2) {
        let before_tid = train_ids[0];
        let current_tid = train_ids[1];
        let before_node_index = *tmp_obj
            .lookup
            .get(&LookupNodeKey::new(before_tid, segment_id, node_type))
            .ok_or(ModelError::ObjectNotFound)?;
        let current_node_index = *tmp_obj
            .lookup
            .get(&LookupNodeKey::new(current_tid, segment_id, node_type))
            .ok_or(ModelError::ObjectNotFound)?;
        let current_node_id = tmp_obj
            .nodes
            .get(current_node_index)
            .ok_or(ModelError::ObjectNotFound)?
            .node_id;
        tmp_obj.nodes[before_node_index]
            .edges
            .push((current_node_id, interval));
    }
    Ok(())
}
