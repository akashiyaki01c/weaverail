//! 列車種別の追加・削除を行う IPC コマンドを定義するモジュール。

use std::sync::Mutex;

use weaverail_model::model::train_type::{TrainType, TrainTypeId};
use weaverail_operation::{
    app::AppState,
    command::{
        CommandError,
        train_type::{AddTrainTypeCommand, RemoveTrainTypeCommand, RenameTrainTypeCommand},
    },
};

/// 新しい列車種別 ID を生成する。
#[tauri::command]
#[specta::specta]
pub async fn new_train_type_id(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<TrainTypeId, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(TrainTypeId::new(
        state.command_manager.project.id_issuer.next(),
    ))
}

/// 列車種別を追加する。
#[tauri::command]
#[specta::specta]
pub async fn add_train_type(
    state: tauri::State<'_, Mutex<AppState>>,
    train_type: TrainType,
) -> Result<(), CommandError> {
    let command = AddTrainTypeCommand::new(train_type.clone());
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;

    let command_manager = &mut state.command_manager;
    command_manager.execute(Box::new(command))?;

    Ok(())
}

/// 列車種別を削除する。
#[tauri::command]
#[specta::specta]
pub async fn remove_train_type(
    state: tauri::State<'_, Mutex<AppState>>,
    train_type_id: TrainTypeId,
) -> Result<(), CommandError> {
    let command = RemoveTrainTypeCommand::new(train_type_id);
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;

    let command_manager = &mut state.command_manager;
    command_manager.execute(Box::new(command))?;

    Ok(())
}


/// 列車種別名を変更する。
#[tauri::command]
#[specta::specta]
pub async fn rename_train_type(
    state: tauri::State<'_, Mutex<AppState>>,
    train_type_id: TrainTypeId,
    name: String,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(RenameTrainTypeCommand::new(train_type_id, &name)))?;
    Ok(())
}
