use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;

use crate::model::{
    line_segment::LineSegmentId, station::StationId, time::Time, track::TrackId, train::TrainId,
};

/// `weft-rail` による 1 列車分の時刻計算結果
#[derive(ts_rs::TS, Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct ResultWeftTrain {
    /// 計算対象の列車 ID
    pub train_id: TrainId,
    /// 駅ごとの到着・出発時刻
    pub times: Vec<ResultWeftTime>,
}

/// 1 駅における列車時刻の計算結果
#[derive(ts_rs::TS, Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct ResultWeftTime {
    /// 対象の列車 ID
    pub train_id: TrainId,
    /// この駅に到着する直前の駅間 ID
    /// 始発側では `None`
    pub before_segment_id: Option<LineSegmentId>,
    /// この駅を出発した直後の駅間 ID
    /// 終着側では `None`
    pub next_segment_id: Option<LineSegmentId>,
    /// 対象の駅 ID
    pub station_id: StationId,
    /// 到着時刻
    /// 始発駅などで存在しない場合は `None`
    pub arrival_time: Option<Time>,
    /// 出発時刻
    /// 終着駅などで存在しない場合は `None`
    pub departure_time: Option<Time>,
    /// 停車種別
    pub stop_type: WeftStopType,
}

/// 時刻計算結果における停車種別
#[derive(ts_rs::TS, Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub enum WeftStopType {
    /// 停車
    #[default]
    Stop,
    /// 通過
    Pass,
}

/// 時刻計算グラフのノード識別子
#[derive(Clone, PartialEq, Default, Eq, Hash, Copy, Debug)]
pub struct NodeId(pub usize);

impl NodeId {
    /// 生のインデックスから `NodeId` を作成する
    pub fn new(value: usize) -> Self {
        Self(value)
    }
}

/// 時刻計算グラフのノード
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WeftNode {
    /// ノード識別子
    pub node_id: NodeId,
    /// 対象の駅 ID
    pub station_id: StationId,
    /// 対象の列車 ID
    pub train_id: TrainId,
    /// 対象の駅間 ID
    pub segment_id: LineSegmentId,
    /// 対象の番線 ID
    pub track_id: TrackId,
    /// 停車種別
    pub stop_type: WeftStopType,
    /// このノードから到達できるノードと、その移動に必要な時刻
    pub edges: SmallVec<[(NodeId, Time); 2]>,
    /// ノード種別
    pub node_type: NodeType,
}

/// 時刻計算グラフにおけるノード種別
#[derive(PartialEq, Clone, Debug, Eq, Hash, Copy, Default)]
pub enum NodeType {
    /// 到着ノード
    #[default]
    Arrival,
    /// 出発ノード
    Departure,
    /// 計算の起点となるルートノード
    Root,
}

/// 時刻計算中に使うノード集合と検索インデックス
#[derive(Clone, PartialEq, Debug, Default)]
pub struct WeftTempObj {
    /// 生成済みノード
    pub nodes: Vec<WeftNode>,
    /// `(train_id, segment_id, node_type)` からノード配列インデックスへの対応表
    pub lookup: FxHashMap<LookupNodeKey, usize>,
}

/// `WeftTempObj` の検索用キー
#[derive(Clone, PartialEq, Debug, Default, Eq, Hash, Copy)]
pub struct LookupNodeKey(u64);

impl LookupNodeKey {
    /// 列車、駅間、ノード種別から検索キーを作成する
    pub fn new(train_id: TrainId, segment_id: LineSegmentId, node_type: NodeType) -> Self {
        let raw_train_id = train_id.0.0;
        let raw_segment_id = segment_id.0.0;
        let raw_node_type = match node_type {
            NodeType::Arrival => 1,
            NodeType::Departure => 2,
            NodeType::Root => 3,
        };
        Self((raw_node_type as u64) << 62 | (raw_segment_id as u64) << 31 | raw_train_id as u64)
    }
}

/// 計算済み時刻グラフの一時保存データ
///
/// 差分計算や再利用のために、ノード、トポロジカル順、時刻、対象プロジェクトの
/// バージョンを保持する
#[derive(PartialEq, Debug, Default)]
pub struct WeftTempStore {
    /// 時刻計算に使ったノード情報
    pub nodes: WeftTempObj,
    /// トポロジカル順に並んだノード参照
    pub node_array: Vec<usize>,
    /// 各ノードの計算時刻
    pub times: Vec<Time>,
    /// 計算元プロジェクトのバージョン
    pub version: u32,
    /// 計算対象の時刻表 ID
    pub timetable_id: crate::model::timetable::TimetableId,
}
