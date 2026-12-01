use std::sync::Mutex;

use indexmap::IndexMap;
use weaverail_model::{model::*, project::WeaverailProject};
use weaverail_operation::{app::AppState, command::CommandError};

#[tauri::command]
#[specta::specta]
pub async fn get_project(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<WeaverailProject, CommandError> {
    Ok(state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .project
        .clone())
}

#[tauri::command]
#[specta::specta]
pub async fn get_stations(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<IndexMap<StationId, Station>, CommandError> {
    Ok(state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .project
        .railway
        .stations
        .clone())
}

#[tauri::command]
#[specta::specta]
pub async fn get_tracks(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<IndexMap<TrackId, Track>, CommandError> {
    Ok(state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .project
        .railway
        .tracks
        .clone())
}

#[tauri::command]
#[specta::specta]
pub async fn get_segments(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<IndexMap<LineSegmentId, LineSegment>, CommandError> {
    Ok(state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .project
        .railway
        .segments
        .clone())
}

#[tauri::command]
#[specta::specta]
pub async fn get_lines(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<IndexMap<LineId, Line>, CommandError> {
    Ok(state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .project
        .railway
        .lines
        .clone())
}

#[tauri::command]
#[specta::specta]
pub async fn get_train_types(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<IndexMap<TrainTypeId, TrainType>, CommandError> {
    Ok(state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .project
        .railway
        .train_types
        .clone())
}

#[tauri::command]
#[specta::specta]
pub async fn get_template_trains(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<IndexMap<TemplateTrainId, TemplateTrain>, CommandError> {
    Ok(state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .project
        .railway
        .template_trains
        .clone())
}

#[tauri::command]
#[specta::specta]
pub async fn get_timetables(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<IndexMap<TimetableId, Timetable>, CommandError> {
    Ok(state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .project
        .railway
        .timetables
        .clone())
}

#[tauri::command]
#[specta::specta]
pub async fn get_trains(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<IndexMap<TrainId, Train>, CommandError> {
    Ok(state
        .lock()
        .map_err(|_| CommandError::MutexLockError)?
        .command_manager
        .project
        .railway
        .trains
        .clone())
}
