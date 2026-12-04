//! 列車順序の同定アルゴリズムを実装するモジュール

use weaverail_model::{
    error::ModelError,
    model::*,
    result_weft::{NodeType, WeftTempObj},
    train_order::{SegmentOrderUpdate, TrainOrderPlan},
};

/// 始発駅時点における発車順序を求める。
///
/// 指定時刻より後に発車するノードの先頭位置を返し、該当ノードがない
/// 場合は `0` を返す。
pub fn get_starting_order_index(
    root: &WeaverailProject,
    obj: &WeftTempObj,
    times: &[Time],
    segment_id: LineSegmentId,
    is_reversed: bool,
    departure_time: Time,
) -> Result<usize, ModelError> {
    let start_sta_id = if is_reversed {
        root.railway
            .segments
            .get(&segment_id)
            .ok_or(ModelError::ObjectNotFound)?
            .end_station(&root.railway)?
            .id
    } else {
        root.railway
            .segments
            .get(&segment_id)
            .ok_or(ModelError::ObjectNotFound)?
            .start_station(&root.railway)?
            .id
    };
    // 始発駅→次駅を走行する列車の発車時刻一覧
    let mut segment_times: Vec<_> = obj
        .nodes
        .iter()
        .filter(|v| {
            v.segment_id == segment_id
                && v.node_type == NodeType::Departure
                && v.station_id == start_sta_id
        })
        .collect();
    segment_times.sort_by(|a, b| times[a.node_id.0].cmp(&times[b.node_id.0]));

    for (i, time) in segment_times.iter().enumerate() {
        println!("{i}: {:?}", times[time.node_id.0]);
        if times[time.node_id.0] > departure_time {
            return Ok(i);
        }
    }

    Ok(0)
}

/// 前区間の列車順序から次区間の発車順序を推定する。
///
/// 戻り値が`Some(usize)`の場合、順序が定まったことを、
/// `None`の場合は順序が定まらず再計算が必要であることを表す。
pub fn get_next_order_index(
    root: &WeaverailProject,
    timetable_id: TimetableId,
    // 前区間の駅間ID
    before_segment_id: LineSegmentId,
    // 前区間が反転しているか
    before_segment_reversed: bool,
    // 次区間の駅間ID
    next_segment_id: LineSegmentId,
    // 次区間が反転しているか
    next_segment_reversed: bool,
    // 前区間での発車順序
    before_segment_order: usize,
) -> Result<Option<usize>, ModelError> {
    let timetable = root
        .railway
        .timetables
        .get(&timetable_id)
        .ok_or(ModelError::ObjectNotFound)?;
    let before_orders = timetable
        .segment_train_orders
        .get(&before_segment_id)
        .ok_or(ModelError::ObjectNotFound)?;
    // 前区間における順序
    let before_orders = if before_segment_reversed {
        &before_orders.retrograde
    } else {
        &before_orders.prograde
    };
    // 前区間の先行列車
    let before_preceding_train = if before_segment_order == 0 {
        None
    } else {
        before_orders.order.get(before_segment_order - 1)
    };
    // 前区間での続行列車
    let before_following_train = before_orders.order.get(before_segment_order + 1);

    let next_orders = timetable
        .segment_train_orders
        .get(&next_segment_id)
        .ok_or(ModelError::ObjectNotFound)?;
    // 次区間における順序
    let next_orders = if next_segment_reversed {
        &next_orders.retrograde
    } else {
        &next_orders.prograde
    };

    // 次区間での先行列車の順序
    let next_before_preceding_train_index = if let Some(preceding_train) = before_preceding_train {
        next_orders
            .order
            .iter()
            .position(|order| order == preceding_train)
    } else {
        None
    };
    // 次区間での続行列車の順序
    let next_before_following_train_index = if let Some(following_train) = before_following_train {
        next_orders
            .order
            .iter()
            .position(|order| order == following_train)
    } else {
        None
    };

    // 条件分岐
    match (before_preceding_train, before_following_train) {
        // 先行列車・続行列車とも前区間に存在しない
        (None, None) => {
            println!("先行列車・続行列車とも前区間に存在しない");
            Ok(None)
        }
        // 先行列車が前区間に存在せず、続行列車が前区間に存在する
        (None, Some(_before_following_train)) => {
            match next_before_following_train_index {
                Some(next_before_following_train_index) => {
                    // 続行列車が次区間にも存在する
                    if next_before_following_train_index == 0 {
                        println!(
                            "先行列車が前区間に存在せず、続行列車が前区間に存在する, 続行列車が次区間にも存在する, 次区間において、続行列車の前に列車が存在しない場合"
                        );
                        // 次区間において、続行列車の前に列車が存在しない場合
                        Ok(Some(next_before_following_train_index))
                    } else {
                        println!(
                            "先行列車が前区間に存在せず、続行列車が前区間に存在する, 続行列車が次区間にも存在する, 次区間において、続行列車の前に列車が存在する場合"
                        );
                        // 次区間において、続行列車の前に列車が存在する場合
                        Ok(None)
                    }
                }
                None => {
                    println!(
                        "先行列車が前区間に存在せず、続行列車が前区間に存在する, 続行列車が次区間に存在しない場合"
                    );
                    // 続行列車が次区間に存在しない
                    Ok(None)
                }
            }
        }
        // 先行列車が前区間に存在し、続行列車が前区間に存在しない
        (Some(_before_preceding_train), None) => {
            match next_before_preceding_train_index {
                Some(next_before_preceding_train_index) => {
                    // 先行列車が次区間にも存在する
                    if next_before_preceding_train_index == next_orders.order.len() - 1 {
                        println!(
                            "先行列車が前区間に存在し、続行列車が前区間に存在しない, 先行列車が次区間にも存在する, 次区間において、先行列車の後に列車が存在しない場合"
                        );
                        // 次区間において、先行列車の後に列車が存在しない場合
                        Ok(Some(next_before_preceding_train_index + 1))
                    } else {
                        println!(
                            "先行列車が前区間に存在し、続行列車が前区間に存在しない, 先行列車が次区間にも存在する, 次区間において、先行列車の後に列車が存在する場合"
                        );
                        // 次区間において、先行列車の後に列車が存在する場合
                        Ok(None)
                    }
                }
                None => {
                    println!(
                        "先行列車が前区間に存在し、続行列車が前区間に存在しない, 先行列車が次区間に存在しない"
                    );
                    // 先行列車が次区間に存在しない
                    Ok(None)
                }
            }
        }
        // 先行列車・続行列車が前区間に存在する
        (Some(_before_preceding_train), Some(_before_following_train)) => {
            match (
                next_before_preceding_train_index,
                next_before_following_train_index,
            ) {
                // 次区間で先行列車・続行列車が存在する
                (
                    Some(next_before_preceding_train_index),
                    Some(next_before_following_train_index),
                ) => {
                    if next_before_preceding_train_index + 1 == next_before_following_train_index {
                        println!(
                            "先行列車・続行列車が前区間に存在する, 次区間で先行列車・続行列車が存在する, 次区間で先行列車→続行列車の順に連続している"
                        );
                        // 次区間で先行列車→続行列車の順に連続している
                        return Ok(Some(next_before_following_train_index));
                    } else if next_before_following_train_index < next_before_preceding_train_index
                    {
                        println!(
                            "先行列車・続行列車が前区間に存在する, 次区間で先行列車・続行列車が存在する, 次区間で続行列車→先行列車の順に連続している (逆転)"
                        );
                        // 次区間で続行列車→先行列車の順に連続している (逆転)
                        // 続行列車と先行列車の間に列車が存在する場合もこれ
                        return Ok(Some(next_before_following_train_index));
                    }

                    // ここで、次区間で列車は、先行列車、続行列車の順番になっている
                    // 先行列車、続行列車の間には他列車が存在している

                    // 次区間での、先行列車〜続行列車に挟まっている列車
                    let between_trains = &next_orders.order
                        [next_before_preceding_train_index + 1..next_before_following_train_index];
                    let has_unknown_train = between_trains
                        .iter()
                        .any(|tid| !before_orders.order.contains(tid));
                    if has_unknown_train {
                        println!(
                            "先行列車・続行列車が前区間に存在する, 次区間で先行列車・続行列車が存在する, 先行列車、続行列車の間には他列車が存在している, 前区間にない列車がある場合"
                        );
                        // 前区間にない列車がある場合
                        return Ok(None);
                    }

                    println!(
                        "先行列車・続行列車が前区間に存在する, 次区間で先行列車・続行列車が存在する, 先行列車、続行列車の間には他列車が存在している, 前区間にない列車がない場合"
                    );
                    for (i, between_train) in between_trains.iter().enumerate() {
                        let before_index = before_orders
                            .order
                            .iter()
                            .position(|t| t == between_train)
                            .unwrap();
                        if before_index < before_segment_order {
                            // 前区間で先行列車より前にあった場合
                            continue;
                        }

                        return Ok(Some(next_before_preceding_train_index + 1 + i));
                    }
                    Ok(Some(next_before_following_train_index))
                }
                // 次区間で先行列車・続行列車が存在しない
                (None, None) => {
                    println!(
                        "先行列車・続行列車が前区間に存在する, 次区間で先行列車・続行列車が存在しない"
                    );
                    Ok(None)
                }
                // 次区間で先行列車が存在せず、続行列車が存在する
                (None, Some(next_before_following_train_index)) => {
                    // 次区間における続行列車の1本前の列車
                    let before_train = if next_before_following_train_index == 0 {
                        None
                    } else {
                        next_orders.order.get(next_before_following_train_index - 1)
                    };

                    if let Some(before_train) = before_train {
                        let is_exist_before_train = before_orders.order.contains(before_train);
                        if is_exist_before_train {
                            println!(
                                "先行列車・続行列車が前区間に存在する, 次区間で先行列車が存在せず、続行列車が存在する, 続行列車の1本前が前区間に存在する"
                            );
                            // 続行列車の1本前が前区間に存在する
                            Ok(Some(next_before_following_train_index))
                        } else {
                            println!(
                                "先行列車・続行列車が前区間に存在する, 次区間で先行列車が存在せず、続行列車が存在する, 続行列車の1本前が前区間に存在しない"
                            );
                            // 続行列車の1本前が前区間に存在しない
                            Ok(None)
                        }
                    } else {
                        println!(
                            "先行列車・続行列車が前区間に存在する, 次区間で先行列車が存在せず、続行列車が存在する, 続行列車の1本前が存在しない"
                        );
                        // 続行列車の1本前が存在しない
                        Ok(Some(next_before_following_train_index))
                    }
                }
                // 次区間で先行列車が存在し、続行列車が存在しない
                (Some(next_before_preceding_train_index), None) => {
                    // 次区間における先行列車の1本後の列車
                    let after_train = next_orders.order.get(next_before_preceding_train_index + 1);

                    if let Some(after_train) = after_train {
                        let is_exist_after_train = before_orders.order.contains(after_train);
                        if is_exist_after_train {
                            // 先行列車の1本後が前区間に存在する
                            println!(
                                "先行列車・続行列車が前区間に存在する, 次区間で先行列車が存在し、続行列車が存在しない, 先行列車の1本後が前区間に存在する"
                            );
                            Ok(Some(next_before_preceding_train_index + 1))
                        } else {
                            println!(
                                "先行列車・続行列車が前区間に存在する, 次区間で先行列車が存在し、続行列車が存在しない, 先行列車の1本後が前区間に存在しない"
                            );
                            // 先行列車の1本後が前区間に存在しない
                            Ok(None)
                        }
                    } else {
                        println!(
                            "先行列車・続行列車が前区間に存在する, 次区間で先行列車が存在し、続行列車が存在しない, 先行列車の1本後が前区間に存在しない"
                        );
                        // 先行列車の1本後が存在しない
                        Ok(Some(next_before_preceding_train_index + 1))
                    }
                }
            }
        }
    }
}

fn get_train_segment(
    root: &WeaverailProject,
    train: TrainId,
) -> Result<Vec<(usize, LineSegmentId, bool)>, ModelError> {
    let train = root
        .railway
        .trains
        .get(&train)
        .ok_or(ModelError::ObjectNotFound)?;
    let mut result: Vec<(usize, LineSegmentId, bool)> = vec![];

    for segment in train.template_segments.iter().enumerate() {
        let segments = root
            .railway
            .template_trains
            .get(&segment.1.template_train_id)
            .ok_or(ModelError::ObjectNotFound)?
            .get_filtered_segment(segment.1.start_station_id, segment.1.end_station_id)?;
        for ls in &segments.1 {
            result.push((segment.0, ls.segment.segment_id, ls.segment.is_reversed));
        }
    }

    Ok(result)
}

/// 列車の発車順序を計算し、モデルへ適用すべき更新計画を返す。
/// モデル自体は変更しない。
pub fn plan_train_order(
    project: &WeaverailProject,
    timetable_id: TimetableId,
    target_train_id: TrainId,
) -> Result<TrainOrderPlan, ModelError> {
    // 計算中はコピーを使い、呼び出し元のモデルは変更しない。
    let mut working = project.clone();

    let original_target_train = working
        .railway
        .trains
        .get(&target_train_id)
        .ok_or(ModelError::ObjectNotFound)?
        .clone();
    let segments: Vec<_> = get_train_segment(&working, target_train_id)?;
    if segments.is_empty() {
        return Err(ModelError::Empty);
    }
    working
        .railway
        .trains
        .get_mut(&target_train_id)
        .ok_or(ModelError::ObjectNotFound)?
        .template_segments = vec![];

    let mut nodes = crate::make_node::make_node(&working, timetable_id)?;
    let mut node_array = crate::sort::sort_node(&nodes)?;
    let mut times = crate::ripple::ripple_node(&nodes, &node_array);

    let mut order: usize;
    let mut departure_time = original_target_train.start_departure_time;
    let mut segment_orders = Vec::new();

    // 初回
    {
        let segment = segments.first().unwrap();
        order = get_starting_order_index(
            &working,
            &nodes,
            &times,
            segment.1,
            segment.2,
            departure_time,
        )?;

        let template_segment = original_target_train.template_segments.first().unwrap();

        let (line_segment_id, start_station, end_station) = {
            let line_segment = working
                .railway
                .segments
                .get(&segment.1)
                .ok_or(ModelError::ObjectNotFound)?;
            if segment.2 {
                (
                    line_segment.id,
                    line_segment.end_station,
                    line_segment.start_station,
                )
            } else {
                (
                    line_segment.id,
                    line_segment.start_station,
                    line_segment.end_station,
                )
            }
        };
        segment_orders.push(SegmentOrderUpdate {
            segment_id: line_segment_id,
            is_reversed: segment.2,
            order,
        });

        working
            .railway
            .trains
            .get_mut(&target_train_id)
            .ok_or(ModelError::ObjectNotFound)?
            .template_segments
            .push(TemplateSegment {
                template_train_id: template_segment.template_train_id,
                start_station_id: start_station,
                end_station_id: end_station,
            });
    }

    let mut before_segment_id = segments.first().unwrap().1;
    let mut before_segment_reversed = segments.first().unwrap().2;

    for (template_idx, segment, is_reversed) in &segments[1..] {
        let current_order = get_next_order_index(
            &working,
            timetable_id,
            before_segment_id,
            before_segment_reversed,
            *segment,
            *is_reversed,
            order,
        )?;

        if let Some(current_order) = current_order {
            order = current_order;
        } else {
            nodes = crate::make_node::make_node(&working, timetable_id)?;
            node_array = crate::sort::sort_node(&nodes)?;
            times = crate::ripple::ripple_node(&nodes, &node_array);

            let before_arrival_station = if before_segment_reversed {
                working
                    .railway
                    .get_segment(before_segment_id)
                    .ok_or(ModelError::ObjectNotFound)?
                    .start_station
            } else {
                working
                    .railway
                    .get_segment(before_segment_id)
                    .ok_or(ModelError::ObjectNotFound)?
                    .end_station
            };
            let before_arrival_time = times[nodes
                .nodes
                .iter()
                .find(|node| {
                    node.node_type == NodeType::Arrival
                        && node.station_id == before_arrival_station
                        && node.train_id == target_train_id
                })
                .ok_or(ModelError::ObjectNotFound)?
                .node_id
                .0];
            departure_time = before_arrival_time + Time::new(0, 0, 30);

            order = get_starting_order_index(
                &working,
                &nodes,
                &times,
                *segment,
                *is_reversed,
                departure_time,
            )?;
        }

        segment_orders.push(SegmentOrderUpdate {
            segment_id: *segment,
            is_reversed: *is_reversed,
            order,
        });

        // 自区間の情報を列車に挿入
        let template_train_id = original_target_train
            .template_segments
            .get(*template_idx)
            .ok_or(ModelError::ObjectNotFound)?
            .template_train_id;
        let (start_station, end_station) = {
            let line_segment = working
                .railway
                .segments
                .get(segment)
                .ok_or(ModelError::ObjectNotFound)?;
            if *is_reversed {
                (line_segment.end_station, line_segment.start_station)
            } else {
                (line_segment.start_station, line_segment.end_station)
            }
        };
        let train = working
            .railway
            .trains
            .get_mut(&target_train_id)
            .ok_or(ModelError::ObjectNotFound)?;
        if *template_idx != train.template_segments.len() - 1 {
            train.template_segments.push(TemplateSegment {
                template_train_id,
                start_station_id: start_station,
                end_station_id: end_station,
            });
        } else {
            let before_template_segment = train
                .template_segments
                .last_mut()
                .ok_or(ModelError::Error)?;
            before_template_segment.end_station_id = end_station;
        }

        before_segment_id = *segment;
        before_segment_reversed = *is_reversed;
    }

    let template_segments = working
        .railway
        .trains
        .get(&target_train_id)
        .ok_or(ModelError::ObjectNotFound)?
        .template_segments
        .clone();

    Ok(TrainOrderPlan {
        timetable_id,
        target_train_id,
        segment_orders,
        template_segments,
    })
}

#[test]
fn test() {
    use weaverail_model::model::train::Train;
    use weaverail_testdata::project::get_test_data_shortly;

    let mut test_data = get_test_data_shortly();
    let timetable_id = test_data
        .railway
        .timetables
        .values()
        .find(|_| true)
        .unwrap()
        .id;

    let mut add_train = Train::new(TrainId(test_data.id_issuer.next()), timetable_id);
    add_train.template_segments = vec![TemplateSegment {
        template_train_id: test_data
            .railway
            .find_template_train_by_name("神姫線下り-普通-基本Ｐ-湊川→姫路")
            .unwrap()
            .id,
        start_station_id: test_data.railway.find_station_by_name("湊川").unwrap().id,
        end_station_id: test_data.railway.find_station_by_name("姫路").unwrap().id,
    }];
    add_train.start_departure_time = Time::new(11, 0, 0);
    test_data
        .railway
        .trains
        .insert(add_train.id, add_train.clone());

    let plan = plan_train_order(&test_data, timetable_id, add_train.id).unwrap();
    assert!(!plan.segment_orders.is_empty());

    let nodes = crate::make_node::make_node(&test_data, timetable_id).unwrap();
    let node_array = crate::sort::sort_node(&nodes).unwrap();
    let times: Vec<Time> = crate::ripple::ripple_node(&nodes, &node_array);
    let result = crate::time_result::get_time_result(&test_data, timetable_id, &nodes, &times);

    println!("result: {:?}", result);
}
