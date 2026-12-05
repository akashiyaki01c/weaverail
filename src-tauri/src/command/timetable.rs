//! 時刻表の追加・削除・改名を行う IPC コマンドを定義するモジュール。

use std::sync::Mutex;

use weaverail_model::model::{line_segment::LineSegmentId, timetable::{Timetable, TimetableId}};
use weaverail_operation::{
    app::AppState,
    command::{
        CommandError,
        timetable::{AddTimetableCommand, ChangeTrainOrderCommand, RemoveTimetableCommand, RenameTimetableCommand},
    },
};

/// 新しい時刻表 ID を生成する。
#[tauri::command]
#[specta::specta]
pub async fn new_timetable_id(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<TimetableId, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(TimetableId::new(
        state.command_manager.project.id_issuer.next(),
    ))
}

/// 時刻表を追加する。
#[tauri::command]
#[specta::specta]
pub async fn add_timetable(
    state: tauri::State<'_, Mutex<AppState>>,
    timetable: Timetable,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(AddTimetableCommand::new(timetable)))?;
    Ok(())
}

/// 時刻表を削除する。
#[tauri::command]
#[specta::specta]
pub async fn remove_timetable(
    state: tauri::State<'_, Mutex<AppState>>,
    timetable_id: TimetableId,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(RemoveTimetableCommand::new(timetable_id)))?;
    Ok(())
}

/// 時刻表名を変更する。
#[tauri::command]
#[specta::specta]
pub async fn rename_timetable(
    state: tauri::State<'_, Mutex<AppState>>,
    timetable_id: TimetableId,
    name: String,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(RenameTimetableCommand::new(timetable_id, &name)))?;
    Ok(())
}

/// 時刻表上の列車順序を変更する。
#[tauri::command]
#[specta::specta]
pub async fn change_train_order(
    state: tauri::State<'_, Mutex<AppState>>,
    timetable_id: TimetableId,
    segment_id: LineSegmentId,
    is_reversed: bool,
    from_index: u32,
    to_index: u32,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.execute(Box::new(ChangeTrainOrderCommand::new(
        timetable_id,
        segment_id,
        is_reversed,
        from_index as usize,
        to_index as usize,
    )))?;
    Ok(())
}
