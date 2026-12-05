//! TauriのIPCで使用するコマンドを定義するモジュール

use std::{collections::HashMap, sync::Mutex};

use tauri::{AppHandle, Emitter};
use warp_rail::{warp_coords, warp_stations};
use weaverail_model::{
    diagram_logical_coord::DiagramLogicalConvert,
    event::EmitEventType,
    model::*,
    result_svg::ResultSvg,
    result_warp::{ResultWarpCoords, ResultWarpStations},
    result_weft::WeftTempStore,
};
use weaverail_operation::{
    app::AppState,
    command::{CommandError, EventEmitter},
};
use weft_rail::{make_node, ripple::ripple_node, sort};

pub mod data;
pub mod line;
pub mod project_io;
pub mod script;
pub mod station;
pub mod template_train;
pub mod timetable;
pub mod train;
pub mod train_type;
pub mod validation;
pub mod weave;

/// Tauri のイベント通知を行う [`EventEmitter`] の実装。
pub struct TauriEmitter {
    handle: AppHandle,
}
/// 新しい `TauriEmitter` を作成する。
impl TauriEmitter {
    pub fn new(handle: AppHandle) -> Self {
        Self { handle }
    }
}
impl EventEmitter for TauriEmitter {
    fn emit(&self, event: EmitEventType, payload: &str) {
        let _ = self
            .handle
            .emit_filter(&EmitEventType::to_string(&event), payload, |_| true);
    }
}

/// 直前のコマンドを取り消す。
#[tauri::command]
pub async fn undo(state: tauri::State<'_, Mutex<AppState>>) -> Result<(), CommandError> {
    let result = state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .undo();
    match result {
        Some(result) => result,
        None => Ok(()),
    }
}

/// Undo 可能かを返す。
#[tauri::command]
pub async fn undoable(state: tauri::State<'_, Mutex<AppState>>) -> Result<bool, CommandError> {
    Ok(state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .undoable())
}

/// 取り消したコマンドを再実行する。
#[tauri::command]
pub async fn redo(state: tauri::State<'_, Mutex<AppState>>) -> Result<(), CommandError> {
    let result = state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .redo();
    match result {
        Some(result) => result,
        None => Ok(()),
    }
}

/// Redo 可能かを返す。
#[tauri::command]
pub async fn redoable(state: tauri::State<'_, Mutex<AppState>>) -> Result<bool, CommandError> {
    Ok(state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .redoable())
}

/// SVG ダイヤグラムを生成する。
#[tauri::command]
pub async fn get_svg(
    state: tauri::State<'_, Mutex<AppState>>,
    result_svg: tauri::State<'_, Mutex<Option<WeftTempStore>>>,
    timetable_id: TimetableId,
    view_settings_id: DiagramViewSettingsId,
    settings: DiagramLogicalConvert,
    start_time: Time,
    end_time: Time,
) -> Result<ResultSvg, CommandError> {
    let start = std::time::Instant::now();
    let root = &state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .project;
    let result_svg = &mut result_svg
        .lock()
        .map_err(|_| CommandError::MutexLockError)?;
    if let Some(cached) = result_svg.as_ref() {
        if cached.version == root.version && cached.timetable_id == timetable_id {
            let coords = warp_coords(root, view_settings_id)?;
            let result = warp_rail::get_svg(
                root,
                timetable_id,
                &cached.nodes,
                &cached.node_array,
                &cached.times,
                &coords,
                settings,
                start_time,
                end_time,
            )?;
            let duration = start.elapsed();
            println!("calc-svg (cached): {}us", duration.as_micros());

            return Ok(result);
        }
    }

    let nodes = make_node::make_node(root, timetable_id)?;
    let node_array = sort::sort_node(&nodes)?;
    let times: Vec<Time> = ripple_node(&nodes, &node_array);

    let coords = warp_coords(root, view_settings_id)?;
    let result = warp_rail::get_svg(
        root,
        timetable_id,
        &nodes,
        &node_array,
        &times,
        &coords,
        settings,
        start_time,
        end_time,
    )?;

    **result_svg = Some(WeftTempStore {
        nodes,
        node_array,
        times,
        version: root.version,
        timetable_id,
    });

    let duration = start.elapsed();
    println!("calc-svg: {}us", duration.as_micros());

    Ok(result)
}

/// 駅間の座標情報を取得する。
#[tauri::command]
pub async fn get_warp_coords(
    state: tauri::State<'_, Mutex<AppState>>,
    view_settings_id: DiagramViewSettingsId,
) -> Result<HashMap<LineSegmentId, ResultWarpCoords>, CommandError> {
    let coords = warp_coords(
        &state
            .lock()
            .map_err(|_| CommandError::MutexLockError)?
            .command_manager
            .project,
        view_settings_id,
    )?;
    Ok(coords)
}

/// 駅の座標情報を取得する。
#[tauri::command]
pub async fn get_warp_stations(
    state: tauri::State<'_, Mutex<AppState>>,
    view_settings_id: DiagramViewSettingsId,
) -> Result<Vec<ResultWarpStations>, CommandError> {
    let coords = warp_stations(
        &state
            .lock()
            .map_err(|_| CommandError::MutexLockError)?
            .command_manager
            .project,
        view_settings_id,
    )?;
    Ok(coords)
}
