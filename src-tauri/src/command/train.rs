//! 列車の追加・削除・改名を行う IPC コマンド。

use std::sync::Mutex;

use weaverail_model::model::{time::Time, timetable::TimetableId, train::{TemplateSegment, Train, TrainId}};
use weaverail_operation::{
    app::AppState,
    command::{
        CommandError,
        train::{
            AddTrainCommand, ChangeDepartureTimeCommand, RemoveTrainCommand, RenameTrainCommand,
            ReplaceTrainOperationCommand,
        },
    },
};

#[tauri::command]
#[specta::specta]
pub async fn new_train_id(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<TrainId, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(TrainId::new(state.command_manager.project.id_issuer.next()))
}

#[tauri::command]
#[specta::specta]
pub async fn add_train(
    state: tauri::State<'_, Mutex<AppState>>,
    timetable_id: TimetableId,
    train: Train,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(AddTrainCommand::new(timetable_id, train)))?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn remove_train(
    state: tauri::State<'_, Mutex<AppState>>,
    train_id: TrainId,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(RemoveTrainCommand::new(train_id)))?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn rename_train(
    state: tauri::State<'_, Mutex<AppState>>,
    train_id: TrainId,
    name: String,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(RenameTrainCommand::new(train_id, &name)))?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn change_train_departure_time(
    state: tauri::State<'_, Mutex<AppState>>,
    train_id: TrainId,
    new_departure_time: Time,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.execute(Box::new(
        ChangeDepartureTimeCommand::new(train_id, new_departure_time),
    ))?;
    Ok(())
}

/// 列車のテンプレート区間を置換する。
#[tauri::command]
#[specta::specta]
pub async fn replace_train_template_segments(
    state: tauri::State<'_, Mutex<AppState>>,
    train_id: TrainId,
    template_segments: Vec<TemplateSegment>,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.execute(Box::new(
        ReplaceTrainOperationCommand::new(train_id, template_segments),
    ))?;
    Ok(())
}
