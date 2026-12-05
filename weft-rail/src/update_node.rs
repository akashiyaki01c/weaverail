use std::collections::HashMap;

use weaverail_model::{error::ModelError, model::*, result_weft::NodeType};

use crate::WeftNode;

fn default_headway() -> Time {
    weaverail_model::model::headway::default_headway()
}

/// 時刻表の変更を既存ノードグラフへ反映する。
///
/// 始発駅の発車時刻変更は現在 no-op で、列車順序変更では隣接列車間の
/// 制約エッジを付け替える。参照対象がない場合はエラーを返す。
pub fn update_node(
    timetable: &Timetable,
    nodes: &mut (WeftNode, HashMap<TrainId, Vec<WeftNode>>),
    update_type: UpdateType,
) -> Result<(), ModelError> {
    match update_type {
        UpdateType::ChangeStartStationDepartureTime(_, _) => {
            // no-op
            Ok(())
        }
        UpdateType::ChangeTrainOrder(change_orders) => {
            for (is_reversed, change_segment_id, before_train_id, current_train_id) in change_orders
            {
                let change_segment = timetable
                    .segment_train_orders
                    .get(&change_segment_id)
                    .ok_or(ModelError::ObjectNotFound)?;
                let change_segment = if is_reversed {
                    &change_segment.retrograde
                } else {
                    &change_segment.prograde
                };
                let before_train_index = change_segment
                    .order
                    .iter()
                    .position(|train| *train == before_train_id)
                    .ok_or(ModelError::ObjectNotFound)?;
                let current_train_index = change_segment
                    .order
                    .iter()
                    .position(|train| *train == current_train_id)
                    .ok_or(ModelError::ObjectNotFound)?;
                if current_train_index - before_train_index != 1 {
                    // no-op
                    unreachable!()
                }
                if before_train_index == 0 {
                    // 前列車が存在しない
                    // 現列車の(前列車→現列車)のエッジを削除
                    // 前列車に(現列車→前列車)のエッジを追加

                    {
                        let current_train_node_id = nodes
                            .1
                            .get(&current_train_id)
                            .ok_or(ModelError::ObjectNotFound)?
                            .iter()
                            .find(|node| {
                                node.segment_id == change_segment_id
                                    && node.node_type == NodeType::Departure
                            })
                            .ok_or(ModelError::ObjectNotFound)?
                            .node_id;
                        let before_train_node: &mut WeftNode = nodes
                            .1
                            .get_mut(&before_train_id)
                            .ok_or(ModelError::ObjectNotFound)?
                            .iter_mut()
                            .find(|node| {
                                node.segment_id == change_segment_id
                                    && node.node_type == NodeType::Departure
                            })
                            .ok_or(ModelError::ObjectNotFound)?;
                        let index = before_train_node
                            .edges
                            .iter()
                            .position(|edge| edge.0 == current_train_node_id)
                            .ok_or(ModelError::ObjectNotFound)?;
                        before_train_node.edges.remove(index);
                    }
                    {
                        let before_train_node_id = nodes
                            .1
                            .get(&before_train_id)
                            .ok_or(ModelError::ObjectNotFound)?
                            .iter()
                            .find(|node| {
                                node.segment_id == change_segment_id
                                    && node.node_type == NodeType::Departure
                            })
                            .ok_or(ModelError::ObjectNotFound)?
                            .node_id;
                        let current_train_node: &mut WeftNode = nodes
                            .1
                            .get_mut(&current_train_id)
                            .ok_or(ModelError::ObjectNotFound)?
                            .iter_mut()
                            .find(|node| {
                                node.segment_id == change_segment_id
                                    && node.node_type == NodeType::Departure
                            })
                            .ok_or(ModelError::ObjectNotFound)?;
                        current_train_node
                            .edges
                            .push((before_train_node_id, default_headway()));
                    }
                    {
                        let current_train_node_id = nodes
                            .1
                            .get(&current_train_id)
                            .ok_or(ModelError::ObjectNotFound)?
                            .iter()
                            .find(|node| {
                                node.segment_id == change_segment_id
                                    && node.node_type == NodeType::Arrival
                            })
                            .ok_or(ModelError::ObjectNotFound)?
                            .node_id;
                        let before_train_node: &mut WeftNode = nodes
                            .1
                            .get_mut(&before_train_id)
                            .ok_or(ModelError::ObjectNotFound)?
                            .iter_mut()
                            .find(|node| {
                                node.segment_id == change_segment_id
                                    && node.node_type == NodeType::Arrival
                            })
                            .ok_or(ModelError::ObjectNotFound)?;
                        let index = before_train_node
                            .edges
                            .iter()
                            .position(|edge| edge.0 == current_train_node_id)
                            .ok_or(ModelError::ObjectNotFound)?;
                        before_train_node.edges.remove(index);
                    }
                    {
                        let before_train_node_id = nodes
                            .1
                            .get(&before_train_id)
                            .ok_or(ModelError::ObjectNotFound)?
                            .iter()
                            .find(|node| {
                                node.segment_id == change_segment_id
                                    && node.node_type == NodeType::Arrival
                            })
                            .ok_or(ModelError::ObjectNotFound)?
                            .node_id;
                        let current_train_node: &mut WeftNode = nodes
                            .1
                            .get_mut(&current_train_id)
                            .ok_or(ModelError::ObjectNotFound)?
                            .iter_mut()
                            .find(|node| {
                                node.segment_id == change_segment_id
                                    && node.node_type == NodeType::Arrival
                            })
                            .ok_or(ModelError::ObjectNotFound)?;
                        current_train_node
                            .edges
                            .push((before_train_node_id, default_headway()));
                    }
                }
            }

            Ok(())
        }
    }
}

/// 既存ノードグラフへ適用できる更新の種類。
pub enum UpdateType {
    /// 始発駅の時刻変更
    ChangeStartStationDepartureTime(TrainId, Time),
    /// 列車の順序変更
    ChangeTrainOrder(Vec<(bool, LineSegmentId, TrainId, TrainId)>),
}

#[cfg(test)]
mod tests {
    use super::*;
    use weaverail_model::{
        model::{
            id::WeaverailId,
            line_segment::LineSegmentId,
            segment_train_order::SegmentTrainOrder,
            station::StationId,
            timetable::{SegmentTrainOrders, Timetable, TimetableId},
            track::TrackId,
        },
        result_weft::{NodeId, NodeType},
    };

    fn train_id(v: u32) -> TrainId {
        TrainId::new(WeaverailId::new(v))
    }
    fn seg_id(v: u32) -> LineSegmentId {
        LineSegmentId::new(WeaverailId::new(v))
    }

    fn node(id: usize, train: TrainId, segment: LineSegmentId, node_type: NodeType) -> WeftNode {
        WeftNode {
            node_id: NodeId::new(id),
            station_id: StationId::new(WeaverailId::new(1)),
            train_id: train,
            segment_id: segment,
            track_id: TrackId::new(WeaverailId::new(1)),
            stop_type: weaverail_model::result_weft::WeftStopType::Stop,
            edges: smallvec::SmallVec::new(),
            node_type,
        }
    }

    fn timetable_with_order(segment: LineSegmentId, order: Vec<TrainId>) -> Timetable {
        let mut tt = Timetable::new(TimetableId::new(WeaverailId::new(1)), "t");
        tt.segment_train_orders.insert(
            segment,
            SegmentTrainOrders {
                prograde: SegmentTrainOrder {
                    segment_id: segment,
                    is_reversed: false,
                    order,
                    ..Default::default()
                },
                retrograde: SegmentTrainOrder::default(),
            },
        );
        tt
    }

    #[test]
    fn change_start_station_departure_time_is_noop() {
        let timetable = Timetable::default();
        let mut nodes = (WeftNode::default(), HashMap::new());
        let before = nodes.clone();
        update_node(
            &timetable,
            &mut nodes,
            UpdateType::ChangeStartStationDepartureTime(train_id(1), Time::new(1, 0, 0)),
        )
        .unwrap();
        assert_eq!(nodes, before);
    }

    #[test]
    fn change_train_order_swaps_edges_for_first_two_trains() {
        let segment = seg_id(10);
        let t1 = train_id(1);
        let t2 = train_id(2);
        let timetable = timetable_with_order(segment, vec![t1, t2]);

        let mut before_dep = node(1, t1, segment, NodeType::Departure);
        let mut before_arr = node(2, t1, segment, NodeType::Arrival);
        let current_dep = node(3, t2, segment, NodeType::Departure);
        let current_arr = node(4, t2, segment, NodeType::Arrival);
        // before -> current (existing order)
        before_dep.edges.push((
            NodeId::new(3),
            weaverail_model::model::headway::default_headway(),
        ));
        before_arr.edges.push((
            NodeId::new(4),
            weaverail_model::model::headway::default_headway(),
        ));

        let mut nodes = (WeftNode::default(), HashMap::new());
        nodes.1.insert(t1, vec![before_dep, before_arr]);
        nodes.1.insert(t2, vec![current_dep, current_arr]);

        update_node(
            &timetable,
            &mut nodes,
            UpdateType::ChangeTrainOrder(vec![(false, segment, t1, t2)]),
        )
        .unwrap();

        let before = nodes.1.get(&t1).unwrap();
        let current = nodes.1.get(&t2).unwrap();
        let before_dep = before
            .iter()
            .find(|n| n.node_type == NodeType::Departure)
            .unwrap();
        let before_arr = before
            .iter()
            .find(|n| n.node_type == NodeType::Arrival)
            .unwrap();
        let current_dep = current
            .iter()
            .find(|n| n.node_type == NodeType::Departure)
            .unwrap();
        let current_arr = current
            .iter()
            .find(|n| n.node_type == NodeType::Arrival)
            .unwrap();

        assert!(before_dep.edges.is_empty());
        assert!(before_arr.edges.is_empty());
        assert_eq!(
            current_dep.edges.as_slice(),
            &[(
                NodeId::new(1),
                weaverail_model::model::headway::default_headway()
            )]
        );
        assert_eq!(
            current_arr.edges.as_slice(),
            &[(
                NodeId::new(2),
                weaverail_model::model::headway::default_headway()
            )]
        );
    }

    #[test]
    fn change_train_order_returns_not_found_for_missing_references() {
        let segment = seg_id(10);
        let t1 = train_id(1);
        let t2 = train_id(2);
        let timetable = timetable_with_order(segment, vec![t1, t2]);
        let mut nodes = (WeftNode::default(), HashMap::new());
        // missing train nodes
        assert_eq!(
            update_node(
                &timetable,
                &mut nodes,
                UpdateType::ChangeTrainOrder(vec![(false, segment, t1, t2)])
            ),
            Err(ModelError::ObjectNotFound)
        );
    }

    #[test]
    fn change_train_order_returns_not_found_for_missing_segment() {
        let timetable = Timetable::default();
        let mut nodes = (WeftNode::default(), HashMap::new());
        assert_eq!(
            update_node(
                &timetable,
                &mut nodes,
                UpdateType::ChangeTrainOrder(vec![(false, seg_id(99), train_id(1), train_id(2))])
            ),
            Err(ModelError::ObjectNotFound)
        );
    }
}
