//! ダイヤグラムの最適化と列車追加を行う IPC コマンドを定義するモジュール。

use std::sync::Mutex;

use weaverail_model::{
    model::timetable::TimetableId,
    result_weft::ResultWeftTrain,
};
use weaverail_operation::{app::AppState, command::CommandError};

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
