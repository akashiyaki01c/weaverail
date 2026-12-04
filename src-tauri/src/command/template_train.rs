//! テンプレート列車の駅間に関する IPC コマンドを定義するモジュール。

use std::sync::Mutex;

use weaverail_model::model::template_train::{
    TemplateTrainId, TemplateTrainSection, TemplateTrainSegment, TemplateTrainSegmentId,
    TemplateTrainStation, TemplateTrainStationId,
};
use weaverail_operation::{
    app::AppState,
    command::{
        CommandError,
        template_train_segment::{
            AddTemplateTrainSegmentCommand, PopBackTemplateTrainSegmentCommand,
            PopFrontTemplateTrainSegmentCommand, UpdateTemplateTrainSectionCommand,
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

/// テンプレート列車に駅間を追加する。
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
        )));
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
        )));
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
        )));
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
        )));
    Ok(())
}
