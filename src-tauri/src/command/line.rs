//! 路線の追加・削除・駅間編集を行う IPC コマンドを定義するモジュール。

use std::sync::Mutex;

use weaverail_model::model::line::{Line, LineId, SegmentRef};
use weaverail_model::model::line_segment::{LineSegment, LineSegmentId};
use weaverail_operation::{
    app::AppState,
    command::{
        CommandError,
        line::{AddLineCommand, RemoveLineCommand, RenameLineCommand},
        segment::{
            AddSegmentCommand, PopBackSegmentCommand, PopFrontSegmentCommand,
            PushBackSegmentCommand, PushFrontSegmentCommand, ReplaceSegmentCommand,
        },
    },
};

/// 新しい路線 ID を生成する。
#[tauri::command]
#[specta::specta]
pub async fn new_line_id(state: tauri::State<'_, Mutex<AppState>>) -> Result<LineId, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(LineId::new(state.command_manager.project.id_issuer.next()))
}

/// 新しい駅間 ID を生成する。
#[tauri::command]
#[specta::specta]
pub async fn new_line_segment_id(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<LineSegmentId, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(LineSegmentId::new(
        state.command_manager.project.id_issuer.next(),
    ))
}

/// 路線を追加する。
#[tauri::command]
#[specta::specta]
pub async fn add_line(
    state: tauri::State<'_, Mutex<AppState>>,
    line: Line,
) -> Result<(), CommandError> {
    let command = AddLineCommand::new(line.clone());
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;

    let command_manager = &mut state.command_manager;
    command_manager.execute(Box::new(command))?;

    Ok(())
}

/// 路線を削除する。
#[tauri::command]
#[specta::specta]
pub async fn remove_line(
    state: tauri::State<'_, Mutex<AppState>>,
    line_id: LineId,
) -> Result<(), CommandError> {
    let command = RemoveLineCommand::new(line_id);
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;

    let command_manager = &mut state.command_manager;
    command_manager.execute(Box::new(command))?;

    Ok(())
}

/// 路線名を変更する。
#[tauri::command]
#[specta::specta]
pub async fn rename_line(
    state: tauri::State<'_, Mutex<AppState>>,
    line_id: LineId,
    name: String,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(RenameLineCommand::new(line_id, &name)))?;
    Ok(())
}

/// 駅間オブジェクトを追加する。
#[tauri::command]
#[specta::specta]
pub async fn add_line_segment(
    state: tauri::State<'_, Mutex<AppState>>,
    segment: LineSegment,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(AddSegmentCommand::new(segment)))?;
    Ok(())
}

/// 路線の末尾に駅間を追加する。
#[tauri::command]
#[specta::specta]
pub async fn push_back_line_segment(
    state: tauri::State<'_, Mutex<AppState>>,
    line_id: LineId,
    segment_id: LineSegmentId,
    is_reversed: bool,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.execute(Box::new(
        PushBackSegmentCommand::new(line_id, segment_id, is_reversed),
    ))?;
    Ok(())
}

/// 路線の先頭に駅間を追加する。
#[tauri::command]
#[specta::specta]
pub async fn push_front_line_segment(
    state: tauri::State<'_, Mutex<AppState>>,
    line_id: LineId,
    segment_id: LineSegmentId,
    is_reversed: bool,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.execute(Box::new(
        PushFrontSegmentCommand::new(line_id, segment_id, is_reversed),
    ))?;
    Ok(())
}

/// 路線の末尾の駅間を削除する。
#[tauri::command]
#[specta::specta]
pub async fn pop_back_line_segment(
    state: tauri::State<'_, Mutex<AppState>>,
    line_id: LineId,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(PopBackSegmentCommand::new(line_id)))?;
    Ok(())
}

/// 路線の先頭の駅間を削除する。
#[tauri::command]
#[specta::specta]
pub async fn pop_front_line_segment(
    state: tauri::State<'_, Mutex<AppState>>,
    line_id: LineId,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(PopFrontSegmentCommand::new(line_id)))?;
    Ok(())
}

/// 路線上の駅間を置換する。
#[tauri::command]
#[specta::specta]
pub async fn replace_line_segment(
    state: tauri::State<'_, Mutex<AppState>>,
    line_id: LineId,
    target_segment_id: LineSegmentId,
    replacements: Vec<SegmentRef>,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.execute(Box::new(ReplaceSegmentCommand::new(
        line_id,
        target_segment_id,
        replacements,
    )))?;
    Ok(())
}
