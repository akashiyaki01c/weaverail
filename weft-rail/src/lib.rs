//! # **weft-rail**
//!
//! 各種制約から列車時刻を算出するクレート
//!
//! 列車の経由地・時刻から有向グラフを生成し、最短距離を求めることによって制約を満たす列車時刻を算出する。
//! 基本的に以下の順序で列車時刻を算出する。
//!
//! 1. `make_node` 有向グラフの列車時刻ノードを生成する
//! 2. `sort` トポロジカルソートによって有向グラフを一次元に整列する
//! 3. `ripple` 列車時刻ノードの実際の時刻を計算する
//! 4. `time_result` 有向グラフ上で算出した時刻を構造体に変換する

pub mod headway;
pub mod make_node;
pub mod ripple;
pub mod shuutle;
pub mod sort;
pub mod time_result;
pub mod update_node;

use weaverail_model::{
    error::ModelError,
    model::*,
    result_weft::{ResultWeftTrain, WeftNode, WeftTempObj},
};

use crate::time_result::get_time_result;

/// 指定した時刻表の列車時刻を計算する高水準API。
///
/// ノード生成、トポロジカルソート、最長経路計算、結果変換を順に実行する。
/// 時刻表や参照先のモデルが存在しない場合は [`ModelError`] を返す。
pub fn weave(
    root: &WeaverailProject,
    timetable_id: TimetableId,
) -> Result<Vec<ResultWeftTrain>, ModelError> {
    let start = std::time::Instant::now();
    let nodes: WeftTempObj = make_node::make_node(root, timetable_id)?;
    let duration = start.elapsed();
    println!("make_node: {}us", duration.as_micros());

    let start = std::time::Instant::now();
    let node_array: Vec<usize> = sort::sort_node(&nodes)?;
    let duration = start.elapsed();
    println!("sort_node: {}us", duration.as_micros());

    let start = std::time::Instant::now();
    let time: Vec<Time> = ripple::ripple_node(&nodes, &node_array);
    let duration = start.elapsed();
    println!("ripple_node: {}us", duration.as_micros());

    let start = std::time::Instant::now();
    let result: Vec<ResultWeftTrain> = get_time_result(root, timetable_id, &nodes, &time)?;
    let duration = start.elapsed();
    println!("get_time: {}us", duration.as_micros());

    Ok(result)
}


#[test]
fn weave_test() {
    let test_data = weaverail_testdata::project::get_test_data();
    let timetable_id = test_data
        .railway.timetables
        .values()
        .next()
        .unwrap()
        .id;

    let result = weave(&test_data, timetable_id).unwrap();
    assert!(!result.is_empty());
}
