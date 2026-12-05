//! プロジェクトの新規作成・読込・保存を行う IPC コマンド。

use std::{path::PathBuf, sync::Mutex};

use tauri::AppHandle;
use weaverail_model::{event::EmitEventType, project::WeaverailProject};
use weaverail_operation::{app::AppState, command::CommandError};

use crate::command::weave::invalidate_weft_cache;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, specta::Type)]
pub struct ProjectFileInfo {
    pub path: Option<String>,
    pub version: u32,
    pub saved_version: u32,
    pub dirty: bool,
}

fn info(state: &AppState) -> ProjectFileInfo {
    let cm = &state.command_manager;
    ProjectFileInfo {
        path: cm.file_path.as_ref().map(|p| p.to_string_lossy().to_string()),
        version: cm.project.version,
        saved_version: cm.saved_version,
        dirty: cm.is_dirty(),
    }
}

fn format_validation_report(report: &weaverail_operation::validation::ValidationReport) -> String {
    let mut lines = Vec::new();
    for d in report.errors().take(20) {
        lines.push(format!("[Error] {}{}{}", d.rule_id, if d.message.is_empty() { "" } else { ": " }, d.message));
        if let Some(path) = &d.path {
            lines.push(format!("  at {path}"));
        }
    }
    let error_count = report.errors().count();
    let warning_count = report.warnings().count();
    if lines.is_empty() {
        format!("Validation failed (errors={error_count}, warnings={warning_count})")
    } else {
        format!("Validation failed (errors={error_count}, warnings={warning_count})\n{}", lines.join("\n"))
    }
}

fn read_project(path: &PathBuf) -> Result<WeaverailProject, CommandError> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let project = match ext {
        "wvr" => weaverail_io::ron_compressed_zstd::read_file(path)
            .map_err(|e| CommandError::Message(e.to_string()))?,
        "wvd" | "" => {
            if path.is_dir() {
                weaverail_io::directory::read_file(path)
                    .map_err(|e| CommandError::Message(e.to_string()))?
            } else {
                return Err(CommandError::Message("Unsupported file extension".to_string()));
            }
        }
        _ => return Err(CommandError::Message("Unsupported file extension".to_string())),
    };

    let report = weaverail_operation::validate_project(&project);
    if !report.is_ok() {
        return Err(CommandError::Message(format_validation_report(&report)));
    }
    Ok(project)
}

fn write_project(path: &PathBuf, project: &WeaverailProject) -> Result<(), CommandError> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    match ext {
        "wvr" => weaverail_io::ron_compressed_zstd::write_file(path, project)
            .map_err(|e| CommandError::Message(e.to_string())),
        "wvd" | "" => {
            if path.is_dir() || ext == "wvd" {
                weaverail_io::directory::write_file(path, project)
                    .map_err(|e| CommandError::Message(e.to_string()))
            } else {
                Err(CommandError::Message("Unsupported file extension".to_string()))
            }
        }
        _ => Err(CommandError::Message("Unsupported file extension".to_string())),
    }
}

#[tauri::command]
#[specta::specta]
pub async fn get_project_file_info(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<ProjectFileInfo, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    Ok(info(&state))
}

#[tauri::command]
#[specta::specta]
pub async fn new_project(
    state: tauri::State<'_, Mutex<AppState>>,
    result_svg: tauri::State<'_, Mutex<Option<weaverail_model::result_weft::WeftTempStore>>>,
) -> Result<ProjectFileInfo, CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.load_project(WeaverailProject::default(), None);
    state.command_manager.emitter.emit(EmitEventType::ScriptExecuted, "");
    invalidate_weft_cache(result_svg.inner())?;
    Ok(info(&state))
}

#[tauri::command]
#[specta::specta]
pub async fn open_sample_project(
    state: tauri::State<'_, Mutex<AppState>>,
    result_svg: tauri::State<'_, Mutex<Option<weaverail_model::result_weft::WeftTempStore>>>,
) -> Result<ProjectFileInfo, CommandError> {
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    let project = weaverail_testdata::project::get_test_data_shortly();
    state.command_manager.load_project(project, None);
    state.command_manager.emitter.emit(EmitEventType::ScriptExecuted, "");
    invalidate_weft_cache(result_svg.inner())?;
    Ok(info(&state))
}

#[tauri::command]
#[specta::specta]
pub async fn open_project_dialog(
    _app: AppHandle,
    state: tauri::State<'_, Mutex<AppState>>,
    result_svg: tauri::State<'_, Mutex<Option<weaverail_model::result_weft::WeftTempStore>>>,
) -> Result<Option<ProjectFileInfo>, CommandError> {
    let picked = rfd::AsyncFileDialog::new()
        .add_filter("Weaverail Project (.wvr)", &["wvr"])
        .set_title("Open Weaverail Project")
        .pick_file()
        .await;
    let Some(file) = picked else { return Ok(None); };
    let path = file.path().to_path_buf();
    let project = read_project(&path)?;
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.load_project(project, Some(path));
    state.command_manager.emitter.emit(EmitEventType::ScriptExecuted, "");
    invalidate_weft_cache(result_svg.inner())?;
    Ok(Some(info(&state)))
}

#[tauri::command]
#[specta::specta]
pub async fn open_project_path(
    path: String,
    state: tauri::State<'_, Mutex<AppState>>,
    result_svg: tauri::State<'_, Mutex<Option<weaverail_model::result_weft::WeftTempStore>>>,
) -> Result<ProjectFileInfo, CommandError> {
    let path = PathBuf::from(path);
    let project = read_project(&path)?;
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.load_project(project, Some(path));
    state.command_manager.emitter.emit(EmitEventType::ScriptExecuted, "");
    invalidate_weft_cache(result_svg.inner())?;
    Ok(info(&state))
}

#[tauri::command]
#[specta::specta]
pub async fn open_project_folder_dialog(
    _app: AppHandle,
    state: tauri::State<'_, Mutex<AppState>>,
    result_svg: tauri::State<'_, Mutex<Option<weaverail_model::result_weft::WeftTempStore>>>,
) -> Result<Option<ProjectFileInfo>, CommandError> {
    let picked = rfd::AsyncFileDialog::new()
        .set_title("Open Weaverail Project Folder (.wvd)")
        .pick_folder()
        .await;
    let Some(folder) = picked else { return Ok(None); };
    let path = folder.path().to_path_buf();
    let project = read_project(&path)?;
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.load_project(project, Some(path));
    state.command_manager.emitter.emit(EmitEventType::ScriptExecuted, "");
    invalidate_weft_cache(result_svg.inner())?;
    Ok(Some(info(&state)))
}

#[tauri::command]
#[specta::specta]
pub async fn save_project(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<ProjectFileInfo, CommandError> {
    // clone to avoid holding lock during IO? small project so fine to hold briefly
    let (path, project) = {
        let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
        let path = state
            .command_manager
            .file_path
            .clone()
            .ok_or_else(|| CommandError::Message("No file path. Use Save As.".to_string()))?;
        (path, state.command_manager.project.clone())
    };
    write_project(&path, &project)?;
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.mark_saved(Some(path));
    Ok(info(&state))
}

#[tauri::command]
#[specta::specta]
pub async fn save_project_as_dialog(
    _app: AppHandle,
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<Option<ProjectFileInfo>, CommandError> {
    let (default_name, project) = {
        let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
        let name = state.command_manager.project.metadata.project_name.clone();
        let name = if name.trim().is_empty() { "project".to_string() } else { name };
        (format!("{name}.wvr"), state.command_manager.project.clone())
    };
    let picked = rfd::AsyncFileDialog::new()
        .add_filter("Weaverail Project (.wvr)", &["wvr"])
        .set_title("Save Weaverail Project")
        .set_file_name(default_name)
        .save_file()
        .await;
    let Some(file) = picked else { return Ok(None); };
    let path = file.path().to_path_buf();
    write_project(&path, &project)?;
    let mut state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    state.command_manager.mark_saved(Some(path));
    Ok(Some(info(&state)))
}
