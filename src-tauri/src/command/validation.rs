//! プロジェクト検証コマンド。

use std::sync::Mutex;

use weaverail_operation::{app::AppState, command::CommandError, validation};

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, specta::Type)]
pub struct DiagnosticDto {
    pub level: String,
    pub rule_id: String,
    pub rule_description: String,
    pub message: String,
    pub path: Option<String>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, specta::Type)]
pub struct ValidationReportDto {
    pub ok: bool,
    pub diagnostics: Vec<DiagnosticDto>,
}

#[tauri::command]
#[specta::specta]
pub async fn validate_project(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<ValidationReportDto, CommandError> {
    let state = state.lock().map_err(|_| CommandError::MutexLockError)?;
    let report = validation::validate_project(&state.command_manager.project);
    Ok(ValidationReportDto {
        ok: report.is_ok(),
        diagnostics: report
            .diagnostics
            .into_iter()
            .map(|d| DiagnosticDto {
                level: format!("{:?}", d.level),
                rule_id: d.rule_id.to_string(),
                rule_description: d.rule_description.to_string(),
                message: d.message,
                path: d.path,
            })
            .collect(),
    })
}
