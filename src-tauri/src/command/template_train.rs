//! テンプレート列車に関する IPC コマンドを定義するモジュール。

use std::sync::Mutex;

use weaverail_model::model::template_train::{
    TemplateTrain, TemplateTrainId, TemplateTrainSection, TemplateTrainSegment,
    TemplateTrainSegmentId, TemplateTrainStation, TemplateTrainStationId,
};
use weaverail_operation::{
    app::AppState,
    command::{
        CommandError,
        template_train::{
            AddTemplateTrainCommand, RemoveTemplateTrainCommand, RenameTemplateTrainCommand,
            UpdateTemplateTrainStartStationCommand,
        },
        template_train_segment::{
            AddTemplateTrainSegmentCommand, PopBackTemplateTrainSegmentCommand,
            PopFrontTemplateTrainSegmentCommand, PushFrontTemplateTrainSegmentCommand,
            ReplaceTemplateTrainSegmentCommand, UpdateTemplateTrainSectionCommand,
        },
    },
};

/// 新しいテンプレート列車駅間 ID を生成する。
#[tauri::command]
pub async fn new_template_train_segment_id(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<TemplateTrainSegmentId, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(TemplateTrainSegmentId::new(
        state.command_manager.project.id_issuer.next(),
    ))
}

/// 新しいテンプレート列車駅 ID を生成する。
#[tauri::command]
pub async fn new_template_train_station_id(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<TemplateTrainStationId, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(TemplateTrainStationId::new(
        state.command_manager.project.id_issuer.next(),
    ))
}

/// テンプレート列車の末尾に駅間を追加する。
#[tauri::command]
pub async fn add_template_train_segment(
    state: tauri::State<'_, Mutex<AppState>>,
    template_train_id: TemplateTrainId,
    segment: TemplateTrainSegment,
    station: TemplateTrainStation,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(AddTemplateTrainSegmentCommand::new(
            template_train_id,
            segment,
            station,
        )))?;
    Ok(())
}

/// テンプレート列車の先頭に駅間を追加する。
#[tauri::command]
pub async fn push_front_template_train_segment(
    state: tauri::State<'_, Mutex<AppState>>,
    template_train_id: TemplateTrainId,
    segment: TemplateTrainSegment,
    station: TemplateTrainStation,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.execute(Box::new(
        PushFrontTemplateTrainSegmentCommand::new(template_train_id, segment, station),
    ))?;
    Ok(())
}

/// テンプレート列車の先頭の駅間を削除する。
#[tauri::command]
pub async fn pop_front_template_train_segment(
    state: tauri::State<'_, Mutex<AppState>>,
    template_train_id: TemplateTrainId,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(PopFrontTemplateTrainSegmentCommand::new(
            template_train_id,
        )))?;
    Ok(())
}

/// テンプレート列車の末尾の駅間を削除する。
#[tauri::command]
pub async fn pop_back_template_train_segment(
    state: tauri::State<'_, Mutex<AppState>>,
    template_train_id: TemplateTrainId,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(PopBackTemplateTrainSegmentCommand::new(
            template_train_id,
        )))?;
    Ok(())
}

/// テンプレート列車の開始駅情報を更新する。
#[tauri::command]
pub async fn update_template_train_start_station(
    state: tauri::State<'_, Mutex<AppState>>,
    template_train_id: TemplateTrainId,
    station: TemplateTrainStation,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.execute(Box::new(
        UpdateTemplateTrainStartStationCommand::new(template_train_id, station),
    ))?;
    Ok(())
}

/// テンプレート列車の指定位置の駅間を更新する。
#[tauri::command]
pub async fn update_template_train_section(
    state: tauri::State<'_, Mutex<AppState>>,
    template_train_id: TemplateTrainId,
    index: usize,
    section: TemplateTrainSection,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(UpdateTemplateTrainSectionCommand::new(
            template_train_id,
            index,
            section,
        )))?;
    Ok(())
}

/// テンプレート列車の指定駅間を置換する。
#[tauri::command]
pub async fn replace_template_train_segment(
    state: tauri::State<'_, Mutex<AppState>>,
    template_train_id: TemplateTrainId,
    target_segment_id: TemplateTrainSegmentId,
    replacement: TemplateTrainSection,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.execute(Box::new(ReplaceTemplateTrainSegmentCommand::new(
        template_train_id,
        target_segment_id,
        replacement,
    )))?;
    Ok(())
}

/// 新しいテンプレート列車 ID を生成する。
#[tauri::command]
#[specta::specta]
pub async fn new_template_train_id(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<TemplateTrainId, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(TemplateTrainId::new(
        state.command_manager.project.id_issuer.next(),
    ))
}

/// テンプレート列車を追加する。
#[tauri::command]
#[specta::specta]
pub async fn add_template_train(
    state: tauri::State<'_, Mutex<AppState>>,
    template_train: TemplateTrain,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(AddTemplateTrainCommand::new(template_train)))?;
    Ok(())
}

/// テンプレート列車を削除する。
#[tauri::command]
#[specta::specta]
pub async fn remove_template_train(
    state: tauri::State<'_, Mutex<AppState>>,
    template_train_id: TemplateTrainId,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state
        .command_manager
        .execute(Box::new(RemoveTemplateTrainCommand::new(template_train_id)))?;
    Ok(())
}

/// テンプレート列車名を変更する。
#[tauri::command]
#[specta::specta]
pub async fn rename_template_train(
    state: tauri::State<'_, Mutex<AppState>>,
    template_train_id: TemplateTrainId,
    name: String,
) -> Result<(), CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.execute(Box::new(RenameTemplateTrainCommand::new(
        template_train_id,
        &name,
    )))?;
    Ok(())
}
