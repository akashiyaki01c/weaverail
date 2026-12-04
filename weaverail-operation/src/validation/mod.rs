//! 検証結果、検証ルール、検証器

mod diagram_view;
mod line;
mod line_segment;
mod station;
mod template_train;
mod timetable;
mod track;
mod train;
mod train_type;

use std::fmt;

use weaverail_model::{
    error::ModelError,
    identity::{ObjectId, ObjectKind},
    project::WeaverailProject,
};

/// 検証対象の範囲
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ValidationScope {
    /// プロジェクト全体
    All,
    /// 指定した種別
    Kind(ObjectKind),
    /// 指定したオブジェクト
    Object(ObjectId),
}

impl ValidationScope {
    /// ルールが対象とする種別が、この範囲に含まれるかを返す
    pub fn includes_kind(self, kind: ObjectKind) -> bool {
        match self {
            Self::All => true,
            Self::Kind(target) => target == kind,
            Self::Object(target) => target.kind == kind,
        }
    }

    /// 指定オブジェクトが、この範囲に含まれるかを返す
    pub fn includes_object(self, object: ObjectId) -> bool {
        match self {
            Self::All => true,
            Self::Kind(kind) => kind == object.kind,
            Self::Object(target) => target == object,
        }
    }
}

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
    /// 機械可読なルール ID
    pub rule_id: &'static str,
    /// ルールの説明
    pub rule_description: &'static str,
    /// 利用者向けメッセージ
    pub message: String,
    /// 対象の位置やパス
    pub path: Option<String>,
}

impl Diagnostic {
    /// 診断を作成する
    pub fn new(
        level: DiagnosticLevel,
        rule_id: &'static str,
        rule_description: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Self {
            level,
            rule_id,
            rule_description,
            message: message.into(),
            path: None,
        }
    }

    /// エラー診断を作成する
    pub fn error(
        rule_id: &'static str,
        rule_description: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Self::new(DiagnosticLevel::Error, rule_id, rule_description, message)
    }

    /// 警告診断を作成する
    pub fn warning(
        rule_id: &'static str,
        rule_description: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Self::new(DiagnosticLevel::Warning, rule_id, rule_description, message)
    }

    /// 対象パスを付与する
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{:?}] {}: {}{}",
            self.level,
            self.rule_id,
            self.message,
            self.path
                .as_ref()
                .map(|p| format!(" ({p})"))
                .unwrap_or_default()
        )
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

    /// 別のレポートを統合する
    pub fn extend(&mut self, other: ValidationReport) {
        self.diagnostics.extend(other.diagnostics);
    }

    /// エラーが存在しない場合に true を返す
    pub fn is_ok(&self) -> bool {
        !self
            .diagnostics
            .iter()
            .any(|d| d.level == DiagnosticLevel::Error)
    }

    /// エラー診断を返す
    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|d| d.level == DiagnosticLevel::Error)
    }

    /// 警告診断を返す
    pub fn warnings(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|d| d.level == DiagnosticLevel::Warning)
    }

    /// `ModelError` からエラー診断を追加する
    pub fn push_model_error(&mut self, err: ModelError, path: Option<String>) {
        let mut diagnostic = Diagnostic::error(
            "project.model.consistency",
            "Model-level consistency check failed",
            err.to_string(),
        );
        if let Some(path) = path {
            diagnostic = diagnostic.with_path(path);
        }
        self.push(diagnostic);
    }
}

/// 検証ルール
pub trait ValidationRule: Send + Sync {
    /// 機械可読なルール ID
    fn id(&self) -> &'static str;
    /// ルールの説明
    fn description(&self) -> &'static str;
    /// 既定の重大度
    fn default_level(&self) -> DiagnosticLevel {
        DiagnosticLevel::Error
    }
    /// 指定範囲でこのルールを実行するか
    fn applies_to(&self, scope: ValidationScope) -> bool;
    /// ルールを評価し、診断をレポートへ追加する
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    );
}

/// ルールを順に実行する検証器
#[derive(Default)]
pub struct Validator {
    rules: Vec<Box<dyn ValidationRule>>,
}

impl Validator {
    /// 空の検証器を作成する
    pub fn new() -> Self {
        Self::default()
    }

    /// 標準ルールを登録した検証器を作成する
    pub fn with_default_rules() -> Self {
        let mut validator = Self::new();
        for rule in standard_rules() {
            validator.register_box(rule);
        }
        validator
    }

    /// ルールを登録する
    pub fn register<R: ValidationRule + 'static>(&mut self, rule: R) {
        self.rules.push(Box::new(rule));
    }

    /// ボックス化されたルールを登録する
    pub fn register_box(&mut self, rule: Box<dyn ValidationRule>) {
        self.rules.push(rule);
    }

    /// 登録済みルール数を返す
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// プロジェクト全体を検証する
    pub fn validate(&self, project: &WeaverailProject) -> ValidationReport {
        self.validate_scope(project, ValidationScope::All)
    }

    /// 指定範囲を検証する
    pub fn validate_scope(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
    ) -> ValidationReport {
        let mut report = ValidationReport::new();
        for rule in &self.rules {
            if rule.applies_to(scope) {
                rule.validate(project, scope, &mut report);
            }
        }
        report
    }
}

/// 標準検証ルールを返す
pub fn standard_rules() -> Vec<Box<dyn ValidationRule>> {
    let mut rules: Vec<Box<dyn ValidationRule>> = Vec::new();
    rules.extend(station::rules());
    rules.extend(track::rules());
    rules.extend(line_segment::rules());
    rules.extend(line::rules());
    rules.extend(train_type::rules());
    rules.extend(template_train::rules());
    rules.extend(timetable::rules());
    rules.extend(train::rules());
    rules.extend(diagram_view::rules());
    rules
}

/// `WeaverailProject` を標準ルールで検証する
pub fn validate_project(project: &WeaverailProject) -> ValidationReport {
    Validator::with_default_rules().validate(project)
}

/// 指定範囲を標準ルールで検証する
pub fn validate_scope(project: &WeaverailProject, scope: ValidationScope) -> ValidationReport {
    Validator::with_default_rules().validate_scope(project, scope)
}

#[cfg(test)]
mod tests {
    use super::*;
    use weaverail_model::model::{StationId, Track, TrackId, id::WeaverailId};

    struct AlwaysWarnRule;
    impl ValidationRule for AlwaysWarnRule {
        fn id(&self) -> &'static str {
            "custom.always_warn"
        }
        fn description(&self) -> &'static str {
            "Custom warning rule"
        }
        fn default_level(&self) -> DiagnosticLevel {
            DiagnosticLevel::Warning
        }
        fn applies_to(&self, _scope: ValidationScope) -> bool {
            true
        }
        fn validate(
            &self,
            _project: &WeaverailProject,
            _scope: ValidationScope,
            report: &mut ValidationReport,
        ) {
            report.push(Diagnostic::warning(self.id(), self.description(), "warn"));
        }
    }

    #[test]
    fn track_rules_are_split() {
        let mut project = WeaverailProject::default();
        let track_id = TrackId::new(WeaverailId::new(1));
        let missing_station = StationId::new(WeaverailId::new(99));
        project
            .railway
            .tracks
            .insert(track_id, Track::new(track_id, missing_station, " "));

        let report = validate_project(&project);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.rule_id == "track.name.not_empty")
        );
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.rule_id == "track.station_id.exists")
        );
    }

    #[test]
    fn validator_is_extensible() {
        let project = WeaverailProject::default();
        let mut validator = Validator::new();
        validator.register(AlwaysWarnRule);
        let report = validator.validate(&project);
        assert_eq!(report.diagnostics.len(), 1);
        assert_eq!(report.diagnostics[0].rule_id, "custom.always_warn");
    }

    #[test]
    fn scope_filters_rules() {
        let mut project = WeaverailProject::default();
        let track_id = TrackId::new(WeaverailId::new(1));
        let missing_station = StationId::new(WeaverailId::new(99));
        project
            .railway
            .tracks
            .insert(track_id, Track::new(track_id, missing_station, " "));

        let report = validate_scope(&project, ValidationScope::Kind(ObjectKind::Station));
        assert!(
            !report
                .diagnostics
                .iter()
                .any(|d| d.rule_id.starts_with("track."))
        );
    }
}
