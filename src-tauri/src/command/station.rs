//! 駅と番線の追加・削除・名前変更を行う IPC コマンドを定義するモジュール。

use std::sync::Mutex;

use weaverail_model::model::{
    station::{Station, StationId},
    track::{Track, TrackId},
};
use weaverail_operation::{
    app::AppState,
    command::{
        CommandError,
        station::RenameStationCommand,
        station::{AddStationCommand, RemoveStationCommand},
        track::{AddTrackCommand, RemoveTrackCommand, RenameTrackCommand},
    },
};

/// 新しい駅 ID を生成する。
#[tauri::command]
#[specta::specta]
pub async fn new_station_id(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<StationId, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(StationId::new(
        state.command_manager.project.id_issuer.next(),
    ))
}

/// 新しい番線 ID を生成する。
#[tauri::command]
#[specta::specta]
pub async fn new_track_id(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<TrackId, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(TrackId::new(state.command_manager.project.id_issuer.next()))
}

/// 駅を追加する。
#[tauri::command]
#[specta::specta]
pub async fn add_station(
    state: tauri::State<'_, Mutex<AppState>>,
    station: Station,
) -> Result<(), CommandError> {
    let command = AddStationCommand::new(station.clone());
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;

    let command_manager = &mut state.command_manager;
    command_manager.execute(Box::new(command))?;

    Ok(())
}

/// 駅を削除する。
#[tauri::command]
#[specta::specta]
pub async fn remove_station(
    state: tauri::State<'_, Mutex<AppState>>,
    station_id: StationId,
) -> Result<(), CommandError> {
    let command = RemoveStationCommand::new(station_id);
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;

    let command_manager = &mut state.command_manager;
    command_manager.execute(Box::new(command))?;

    Ok(())
}

/// 駅の名前を変更する。
#[tauri::command]
#[specta::specta]
pub async fn rename_station(
    state: tauri::State<'_, Mutex<AppState>>,
    station_id: StationId,
    name: String,
) -> Result<(), CommandError> {
    let command = RenameStationCommand::new(station_id, &name);
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.execute(Box::new(command))?;
    Ok(())
}

/// 番線を追加する。
#[tauri::command]
#[specta::specta]
pub async fn add_track(
    state: tauri::State<'_, Mutex<AppState>>,
    track: Track,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    let _ = state
        .command_manager
        .execute(Box::new(AddTrackCommand::new(track)));
    Ok(())
}

/// 番線を削除する。
#[tauri::command]
#[specta::specta]
pub async fn remove_track(
    state: tauri::State<'_, Mutex<AppState>>,
    track_id: TrackId,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    let _ = state
        .command_manager
        .execute(Box::new(RemoveTrackCommand::new(track_id)));
    Ok(())
}

/// 番線の名前を変更する。
#[tauri::command]
#[specta::specta]
pub async fn rename_track(
    state: tauri::State<'_, Mutex<AppState>>,
    track_id: TrackId,
    name: String,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    let _ = state
        .command_manager
        .execute(Box::new(RenameTrackCommand::new(track_id, &name)));
    Ok(())
}
