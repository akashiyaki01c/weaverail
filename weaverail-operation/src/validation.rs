//! 検証結果と診断情報

use weaverail_model::{error::ModelError, project::WeaverailProject};

/// 診断の重大度
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiagnosticLevel {
    /// 処理を続行できない問題
    Error,
    /// 注意が必要だが処理継続は可能な問題
    Warning,
}

/// 検証や操作で得られた診断情報
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Diagnostic {
    /// 重大度
    pub level: DiagnosticLevel,
    /// 機械可読なコード
    pub code: &'static str,
    /// 利用者向けメッセージ
    pub message: String,
    /// 対象の位置やパス
    pub path: Option<String>,
}

impl Diagnostic {
    /// エラー診断を作成する
    pub fn error(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            level: DiagnosticLevel::Error,
            code,
            message: message.into(),
            path: None,
        }
    }

    /// 警告診断を作成する
    pub fn warning(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            level: DiagnosticLevel::Warning,
            code,
            message: message.into(),
            path: None,
        }
    }

    /// 対象パスを付与する
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
}

/// 検証結果
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ValidationReport {
    /// 診断の一覧
    pub diagnostics: Vec<Diagnostic>,
}

impl ValidationReport {
    /// 空のレポートを作成する
    pub fn new() -> Self {
        Self::default()
    }

    /// 診断を追加する
    pub fn push(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    /// エラーが存在しない場合に true を返す
    pub fn is_ok(&self) -> bool {
        !self
            .diagnostics
            .iter()
            .any(|d| d.level == DiagnosticLevel::Error)
    }

    /// `ModelError` からエラー診断を追加する
    pub fn push_model_error(&mut self, err: ModelError, path: Option<String>) {
        let mut diagnostic = Diagnostic::error("model_error", err.to_string());
        if let Some(path) = path {
            diagnostic = diagnostic.with_path(path);
        }
        self.push(diagnostic);
    }
}

/// `WeaverailProject` の薄い不変条件検証を `ValidationReport` として返す
pub fn validate_project(project: &WeaverailProject) -> ValidationReport {
    let mut report = ValidationReport::new();
    if let Err(err) = project.validate() {
        report.push_model_error(err, Some("project".to_string()));
    }
    report
}
