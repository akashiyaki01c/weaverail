//! 路線の追加・削除を行う IPC コマンドを定義するモジュール。

use std::sync::Mutex;

use weaverail_model::model::line::{Line, LineId};
use weaverail_operation::{
    app::AppState,
    command::{
        CommandError,
        line::{AddLineCommand, RemoveLineCommand, RenameLineCommand},
    },
};

/// 新しい路線 ID を生成する。
#[tauri::command]
#[specta::specta]
pub async fn new_line_id(state: tauri::State<'_, Mutex<AppState>>) -> Result<LineId, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(LineId::new(state.command_manager.project.id_issuer.next()))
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
