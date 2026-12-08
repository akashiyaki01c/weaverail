//! Tauri の IPC コマンド群とアプリケーション起動処理を提供するクレート。

pub mod command;

use std::sync::Mutex;

use tauri::Manager;
use weaverail_model::result_weft::WeftTempStore;
use weaverail_operation::app::AppState;

use crate::command::TauriEmitter;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle();
            let app_state = AppState::new(Box::new(TauriEmitter::new(handle.clone())));

            app.manage(Mutex::new(app_state));
            app.manage::<Mutex<Option<WeftTempStore>>>(Mutex::new(None));
            app.manage(Mutex::new(
                crate::command::script::ScriptSession::new()
                    .expect("Failed to initialize scripting session"),
            ));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            crate::command::data::get_project,
            crate::command::project_io::get_project_file_info,
            crate::command::project_io::new_project,
            crate::command::project_io::open_sample_project,
            crate::command::project_io::open_project_dialog,
            crate::command::project_io::open_project_path,
            crate::command::project_io::open_project_folder_dialog,
            crate::command::project_io::save_project,
            crate::command::project_io::save_project_as_dialog,
            crate::command::data::get_stations,
            crate::command::data::get_tracks,
            crate::command::data::get_segments,
            crate::command::data::get_lines,
            crate::command::data::get_train_types,
            crate::command::data::get_template_trains,
            crate::command::data::get_timetables,
            crate::command::data::get_trains,
            crate::command::redo,
            crate::command::undo,
            crate::command::redoable,
            crate::command::undoable,
            crate::command::get_svg,
            crate::command::get_warp_coords,
            crate::command::get_warp_stations,
            crate::command::validation::validate_project,
            crate::command::station::new_station_id,
            crate::command::station::new_track_id,
            crate::command::station::add_station,
            crate::command::station::remove_station,
            crate::command::station::rename_station,
            crate::command::station::add_track,
            crate::command::station::remove_track,
            crate::command::station::rename_track,
            crate::command::script::run_script,
            crate::command::script::reset_script_session,
            crate::command::line::new_line_id,
            crate::command::line::new_line_segment_id,
            crate::command::line::add_line,
            crate::command::line::remove_line,
            crate::command::line::rename_line,
            crate::command::line::add_line_segment,
            crate::command::line::push_back_line_segment,
            crate::command::line::push_front_line_segment,
            crate::command::line::pop_back_line_segment,
            crate::command::line::pop_front_line_segment,
            crate::command::line::replace_line_segment,
            crate::command::train_type::new_train_type_id,
            crate::command::train_type::add_train_type,
            crate::command::train_type::remove_train_type,
            crate::command::train_type::rename_train_type,
            crate::command::timetable::new_timetable_id,
            crate::command::timetable::add_timetable,
            crate::command::timetable::remove_timetable,
            crate::command::timetable::rename_timetable,
            crate::command::timetable::change_train_order,
            crate::command::train::new_train_id,
            crate::command::train::add_train,
            crate::command::train::remove_train,
            crate::command::train::rename_train,
            crate::command::train::change_train_departure_time,
            crate::command::train::replace_train_template_segments,
            crate::command::template_train::new_template_train_id,
            crate::command::template_train::add_template_train,
            crate::command::template_train::remove_template_train,
            crate::command::template_train::rename_template_train,
            crate::command::template_train::new_template_train_segment_id,
            crate::command::template_train::new_template_train_station_id,
            crate::command::template_train::add_template_train_segment,
            crate::command::template_train::push_front_template_train_segment,
            crate::command::template_train::pop_front_template_train_segment,
            crate::command::template_train::pop_back_template_train_segment,
            crate::command::template_train::update_template_train_start_station,
            crate::command::template_train::update_template_train_section,
            crate::command::template_train::replace_template_train_segment,
            crate::command::weave::weave
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
