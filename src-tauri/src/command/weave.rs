//! ダイヤグラムの最適化と列車追加を行う IPC コマンドを定義するモジュール。

use std::sync::Mutex;

use tauri::{AppHandle, Emitter};
use weaverail_model::{
    event::EmitEventType,
    model::{
        time::Time,
        timetable::TimetableId,
        train::{TemplateSegment, Train, TrainId},
    },
    result_weft::ResultWeftTrain,
};
use weaverail_operation::{
    app::AppState,
    command::{
        CommandError, SetTrainOrderCommand,
        train::{AddTrainCommand, RemoveTrainCommand, RenameTrainCommand},
    },
};
use weft_rail::shuutle::plan_train_order;

/// Weft計算キャッシュを無効化する。
pub fn invalidate_weft_cache(
    result_svg: &Mutex<Option<weaverail_model::result_weft::WeftTempStore>>,
) -> Result<(), CommandError> {
    let mut cache = result_svg.lock().map_err(|_| CommandError::MutexLockError)?;
    *cache = None;
    Ok(())
}

/// ダイヤグラムの最適化済み列車時刻を計算する。
#[tauri::command]
#[specta::specta]
pub async fn weave(
    timetable_id: TimetableId,
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<Vec<ResultWeftTrain>, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(weft_rail::weave(
        &state.command_manager.project,
        timetable_id,
    )?)
}

/// テスト用に train を追加し、順序を設定する。
#[tauri::command]
#[specta::specta]
pub async fn debug_insert_train(
    starting_departure_time: Time,
    timetable_id: TimetableId,
    state: tauri::State<'_, Mutex<AppState>>,
    handle: AppHandle,
) -> Result<(), CommandError> {
    let start = std::time::Instant::now();

    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;

    let (template_train_id, start_station_id, end_station_id) = {
        let project = &state.command_manager.project;
        (
            project
                .railway
                .find_template_train_by_name("神姫線下り-普通-基本Ｐ-湊川→姫路")
                .ok_or(CommandError::TargetObjectNotFound)?
                .id,
            project
                .railway
                .find_station_by_name("湊川")
                .ok_or(CommandError::TargetObjectNotFound)?
                .id,
            project
                .railway
                .find_station_by_name("姫路")
                .ok_or(CommandError::TargetObjectNotFound)?
                .id,
        )
    };

    let train_id = TrainId(state.command_manager.project.id_issuer.next());
    let mut add_train = Train::new(train_id, timetable_id);
    add_train.template_segments = vec![TemplateSegment {
        template_train_id,
        start_station_id,
        end_station_id,
    }];
    add_train.start_departure_time = starting_departure_time;

    state
        .command_manager
        .execute(Box::new(AddTrainCommand::new(timetable_id, add_train)))?;

    let plan = plan_train_order(&state.command_manager.project, timetable_id, train_id)?;
    let command = SetTrainOrderCommand::new(&state.command_manager.project, plan);
    state.command_manager.execute(Box::new(command))?;

    let _ = handle.emit(EmitEventType::TrainOrderChanged.into(), ());

    let duration = start.elapsed();
    println!("insert-train {:?}us", duration.as_micros());

    Ok(())
}
