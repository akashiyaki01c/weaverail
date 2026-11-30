//! 列車の発車順序を更新するための計画データを表す。

use serde::{Deserialize, Serialize};

use crate::model::{LineSegmentId, TemplateSegment, TimetableId, TrainId};

/// 1区間の発車順序更新内容。
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SegmentOrderUpdate {
    pub segment_id: LineSegmentId,
    pub is_reversed: bool,
    pub order: usize,
}

/// `weft-rail` が計算した列車順序の更新計画。
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct TrainOrderPlan {
    pub timetable_id: TimetableId,
    pub target_train_id: TrainId,
    pub segment_orders: Vec<SegmentOrderUpdate>,
    pub template_segments: Vec<TemplateSegment>,
}
