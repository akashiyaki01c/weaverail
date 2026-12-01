//! ダイヤグラム座標計算の結果型

use serde::{Deserialize, Serialize};

use crate::model::{line_segment::LineSegmentId, station::StationId};

/// 1 駅間のダイヤグラム表示座標
#[derive(ts_rs::TS, Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct ResultWarpCoords {
    /// 駅間の上端 Y 座標
    pub upper_y: f64,
    /// 駅間の下端 Y 座標
    pub lower_y: f64,
    /// 対象の駅間 ID
    pub segment_id: LineSegmentId,
    /// 表示方向が逆転しているか
    pub is_reversed: bool,
}

/// 1 駅のダイヤグラム表示座標
#[derive(ts_rs::TS, Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct ResultWarpStations {
    /// 駅の Y 座標
    pub y_coord: f64,
    /// 対象の駅 ID
    pub station_id: StationId,
    /// 表示用の駅名
    pub name: String,
}
