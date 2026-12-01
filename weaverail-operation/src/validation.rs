//! 検証結果と診断情報

use std::fmt;

use weaverail_model::{
    error::ModelError,
    model::DiagramViewSegment,
    project::WeaverailProject,
};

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
    pub fn error(rule_id: &'static str, rule_description: &'static str, message: impl Into<String>) -> Self {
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
    /// ルールを評価し、診断をレポートへ追加する
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport);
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

    /// 登録済みルールを実行する
    pub fn validate(&self, project: &WeaverailProject) -> ValidationReport {
        let mut report = ValidationReport::new();
        for rule in &self.rules {
            rule.validate(project, &mut report);
        }
        report
    }

    /// 登録済みルール数を返す
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }
}

/// 標準検証ルールを返す
pub fn standard_rules() -> Vec<Box<dyn ValidationRule>> {
    vec![
        Box::new(StationNameNotEmptyRule),
        Box::new(TrackNameNotEmptyRule),
        Box::new(TrackStationExistsRule),
        Box::new(SegmentEndpointsExistRule),
        Box::new(SegmentEndpointsDistinctRule),
        Box::new(LineNameNotEmptyRule),
        Box::new(LineSegmentExistsRule),
        Box::new(TrainTypeNameNotEmptyRule),
        Box::new(TemplateTrainNameNotEmptyRule),
        Box::new(TemplateTrainTypeExistsRule),
        Box::new(TemplateTrainStationExistsRule),
        Box::new(TemplateTrainTrackExistsRule),
        Box::new(TemplateTrainSegmentExistsRule),
        Box::new(TimetableNameNotEmptyRule),
        Box::new(TrainNameNotEmptyRule),
        Box::new(TrainTimetableExistsRule),
        Box::new(TrainTemplateTrainExistsRule),
        Box::new(TrainTemplateStationExistsRule),
        Box::new(DiagramViewNameNotEmptyRule),
        Box::new(DiagramViewSegmentExistsRule),
    ]
}

/// `WeaverailProject` を標準ルールで検証する
pub fn validate_project(project: &WeaverailProject) -> ValidationReport {
    Validator::with_default_rules().validate(project)
}

struct StationNameNotEmptyRule;
impl ValidationRule for StationNameNotEmptyRule {
    fn id(&self) -> &'static str { "station.name.not_empty" }
    fn description(&self) -> &'static str { "Station name must not be empty" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, station) in &project.railway.stations {
            if station.name.trim().is_empty() {
                report.push(Diagnostic::error(self.id(), self.description(), format!("Station {id} name must not be empty")).with_path(format!("railway.stations[{id}].name")));
            }
        }
    }
}

struct TrackNameNotEmptyRule;
impl ValidationRule for TrackNameNotEmptyRule {
    fn id(&self) -> &'static str { "track.name.not_empty" }
    fn description(&self) -> &'static str { "Track name must not be empty" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, track) in &project.railway.tracks {
            if track.name.trim().is_empty() {
                report.push(Diagnostic::error(self.id(), self.description(), format!("Track {id} name must not be empty")).with_path(format!("railway.tracks[{id}].name")));
            }
        }
    }
}

struct TrackStationExistsRule;
impl ValidationRule for TrackStationExistsRule {
    fn id(&self) -> &'static str { "track.station_id.exists" }
    fn description(&self) -> &'static str { "Track.station_id must reference an existing Station" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, track) in &project.railway.tracks {
            if !project.railway.stations.contains_key(&track.station_id) {
                report.push(Diagnostic::error(self.id(), self.description(), format!("Track {id} references missing station {}", track.station_id)).with_path(format!("railway.tracks[{id}].station_id")));
            }
        }
    }
}

struct SegmentEndpointsExistRule;
impl ValidationRule for SegmentEndpointsExistRule {
    fn id(&self) -> &'static str { "segment.endpoint.exists" }
    fn description(&self) -> &'static str { "LineSegment endpoints must reference existing Stations" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, segment) in &project.railway.segments {
            if !project.railway.stations.contains_key(&segment.start_station) {
                report.push(Diagnostic::error(self.id(), self.description(), format!("Segment {id} references missing start station {}", segment.start_station)).with_path(format!("railway.segments[{id}].start_station")));
            }
            if !project.railway.stations.contains_key(&segment.end_station) {
                report.push(Diagnostic::error(self.id(), self.description(), format!("Segment {id} references missing end station {}", segment.end_station)).with_path(format!("railway.segments[{id}].end_station")));
            }
        }
    }
}

struct SegmentEndpointsDistinctRule;
impl ValidationRule for SegmentEndpointsDistinctRule {
    fn id(&self) -> &'static str { "segment.endpoint.distinct" }
    fn description(&self) -> &'static str { "LineSegment start and end stations should be different" }
    fn default_level(&self) -> DiagnosticLevel { DiagnosticLevel::Warning }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, segment) in &project.railway.segments {
            if segment.start_station == segment.end_station {
                report.push(Diagnostic::warning(self.id(), self.description(), format!("Segment {id} has identical start and end station {}", segment.start_station)).with_path(format!("railway.segments[{id}]")));
            }
        }
    }
}

struct LineNameNotEmptyRule;
impl ValidationRule for LineNameNotEmptyRule {
    fn id(&self) -> &'static str { "line.name.not_empty" }
    fn description(&self) -> &'static str { "Line name must not be empty" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, line) in &project.railway.lines {
            if line.name.trim().is_empty() {
                report.push(Diagnostic::error(self.id(), self.description(), format!("Line {id} name must not be empty")).with_path(format!("railway.lines[{id}].name")));
            }
        }
    }
}

struct LineSegmentExistsRule;
impl ValidationRule for LineSegmentExistsRule {
    fn id(&self) -> &'static str { "line.segment.exists" }
    fn description(&self) -> &'static str { "Line.segments must reference existing LineSegments" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, line) in &project.railway.lines {
            for (idx, seg_ref) in line.segments.iter().enumerate() {
                if !project.railway.segments.contains_key(&seg_ref.segment_id) {
                    report.push(Diagnostic::error(self.id(), self.description(), format!("Line {id} references missing segment {}", seg_ref.segment_id)).with_path(format!("railway.lines[{id}].segments[{idx}].segment_id")));
                }
            }
        }
    }
}

struct TrainTypeNameNotEmptyRule;
impl ValidationRule for TrainTypeNameNotEmptyRule {
    fn id(&self) -> &'static str { "train_type.name.not_empty" }
    fn description(&self) -> &'static str { "TrainType name must not be empty" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, train_type) in &project.railway.train_types {
            if train_type.name.trim().is_empty() {
                report.push(Diagnostic::error(self.id(), self.description(), format!("TrainType {id} name must not be empty")).with_path(format!("railway.train_types[{id}].name")));
            }
        }
    }
}

struct TemplateTrainNameNotEmptyRule;
impl ValidationRule for TemplateTrainNameNotEmptyRule {
    fn id(&self) -> &'static str { "template_train.name.not_empty" }
    fn description(&self) -> &'static str { "TemplateTrain name must not be empty" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, train) in &project.railway.template_trains {
            if train.name.trim().is_empty() {
                report.push(Diagnostic::error(self.id(), self.description(), format!("TemplateTrain {id} name must not be empty")).with_path(format!("railway.template_trains[{id}].name")));
            }
        }
    }
}

struct TemplateTrainTypeExistsRule;
impl ValidationRule for TemplateTrainTypeExistsRule {
    fn id(&self) -> &'static str { "template_train.train_type_id.exists" }
    fn description(&self) -> &'static str { "TemplateTrain.train_type_id must reference an existing TrainType" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, train) in &project.railway.template_trains {
            if !project.railway.train_types.contains_key(&train.train_type_id) {
                report.push(Diagnostic::error(self.id(), self.description(), format!("TemplateTrain {id} references missing train type {}", train.train_type_id)).with_path(format!("railway.template_trains[{id}].train_type_id")));
            }
        }
    }
}

struct TemplateTrainStationExistsRule;
impl ValidationRule for TemplateTrainStationExistsRule {
    fn id(&self) -> &'static str { "template_train.station.exists" }
    fn description(&self) -> &'static str { "TemplateTrain station references must exist" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, train) in &project.railway.template_trains {
            check_station_ref(project, report, self, train.start_station.station_id, format!("railway.template_trains[{id}].start_station.station_id"), format!("TemplateTrain {id} references missing station {}", train.start_station.station_id));
            for (idx, section) in train.segments.iter().enumerate() {
                check_station_ref(project, report, self, section.station.station_id, format!("railway.template_trains[{id}].segments[{idx}].station.station_id"), format!("TemplateTrain {id} references missing station {}", section.station.station_id));
            }
        }
    }
}

struct TemplateTrainTrackExistsRule;
impl ValidationRule for TemplateTrainTrackExistsRule {
    fn id(&self) -> &'static str { "template_train.track.exists" }
    fn description(&self) -> &'static str { "TemplateTrain track references must exist" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, train) in &project.railway.template_trains {
            check_track_ref(project, report, self, train.start_station.track_id, format!("railway.template_trains[{id}].start_station.track_id"), format!("TemplateTrain {id} references missing track {}", train.start_station.track_id));
            for (idx, section) in train.segments.iter().enumerate() {
                check_track_ref(project, report, self, section.station.track_id, format!("railway.template_trains[{id}].segments[{idx}].station.track_id"), format!("TemplateTrain {id} references missing track {}", section.station.track_id));
            }
        }
    }
}

struct TemplateTrainSegmentExistsRule;
impl ValidationRule for TemplateTrainSegmentExistsRule {
    fn id(&self) -> &'static str { "template_train.segment.exists" }
    fn description(&self) -> &'static str { "TemplateTrain segment references must exist" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, train) in &project.railway.template_trains {
            for (idx, section) in train.segments.iter().enumerate() {
                if !project.railway.segments.contains_key(&section.segment.segment_id) {
                    report.push(Diagnostic::error(self.id(), self.description(), format!("TemplateTrain {id} references missing segment {}", section.segment.segment_id)).with_path(format!("railway.template_trains[{id}].segments[{idx}].segment.segment_id")));
                }
            }
        }
    }
}

struct TimetableNameNotEmptyRule;
impl ValidationRule for TimetableNameNotEmptyRule {
    fn id(&self) -> &'static str { "timetable.name.not_empty" }
    fn description(&self) -> &'static str { "Timetable name must not be empty" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, timetable) in &project.railway.timetables {
            if timetable.name.trim().is_empty() {
                report.push(Diagnostic::error(self.id(), self.description(), format!("Timetable {id} name must not be empty")).with_path(format!("railway.timetables[{id}].name")));
            }
        }
    }
}

struct TrainNameNotEmptyRule;
impl ValidationRule for TrainNameNotEmptyRule {
    fn id(&self) -> &'static str { "train.name.not_empty" }
    fn description(&self) -> &'static str { "Train name must not be empty" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, train) in &project.railway.trains {
            if train.name.trim().is_empty() {
                report.push(Diagnostic::error(self.id(), self.description(), format!("Train {id} name must not be empty")).with_path(format!("railway.trains[{id}].name")));
            }
        }
    }
}

struct TrainTimetableExistsRule;
impl ValidationRule for TrainTimetableExistsRule {
    fn id(&self) -> &'static str { "train.timetable_id.exists" }
    fn description(&self) -> &'static str { "Train.timetable_id must reference an existing Timetable" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, train) in &project.railway.trains {
            if !project.railway.timetables.contains_key(&train.timetable_id) {
                report.push(Diagnostic::error(self.id(), self.description(), format!("Train {id} references missing timetable {}", train.timetable_id)).with_path(format!("railway.trains[{id}].timetable_id")));
            }
        }
    }
}

struct TrainTemplateTrainExistsRule;
impl ValidationRule for TrainTemplateTrainExistsRule {
    fn id(&self) -> &'static str { "train.template_train.exists" }
    fn description(&self) -> &'static str { "Train.template_segments must reference existing TemplateTrains" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, train) in &project.railway.trains {
            for (idx, seg) in train.template_segments.iter().enumerate() {
                if !project.railway.template_trains.contains_key(&seg.template_train_id) {
                    report.push(Diagnostic::error(self.id(), self.description(), format!("Train {id} references missing template train {}", seg.template_train_id)).with_path(format!("railway.trains[{id}].template_segments[{idx}].template_train_id")));
                }
            }
        }
    }
}

struct TrainTemplateStationExistsRule;
impl ValidationRule for TrainTemplateStationExistsRule {
    fn id(&self) -> &'static str { "train.template_station.exists" }
    fn description(&self) -> &'static str { "Train.template_segments station references must exist" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, train) in &project.railway.trains {
            for (idx, seg) in train.template_segments.iter().enumerate() {
                check_station_ref(project, report, self, seg.start_station_id, format!("railway.trains[{id}].template_segments[{idx}].start_station_id"), format!("Train {id} references missing station {}", seg.start_station_id));
                check_station_ref(project, report, self, seg.end_station_id, format!("railway.trains[{id}].template_segments[{idx}].end_station_id"), format!("Train {id} references missing station {}", seg.end_station_id));
            }
        }
    }
}

struct DiagramViewNameNotEmptyRule;
impl ValidationRule for DiagramViewNameNotEmptyRule {
    fn id(&self) -> &'static str { "diagram_view.name.not_empty" }
    fn description(&self) -> &'static str { "DiagramViewSettings name must not be empty" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, view) in &project.views.diagram_views {
            if view.name.trim().is_empty() {
                report.push(Diagnostic::error(self.id(), self.description(), format!("DiagramViewSettings {id} name must not be empty")).with_path(format!("views.diagram_views[{id}].name")));
            }
        }
    }
}

struct DiagramViewSegmentExistsRule;
impl ValidationRule for DiagramViewSegmentExistsRule {
    fn id(&self) -> &'static str { "diagram_view.segment.exists" }
    fn description(&self) -> &'static str { "DiagramViewSettings segments must reference existing LineSegments" }
    fn validate(&self, project: &WeaverailProject, report: &mut ValidationReport) {
        for (id, view) in &project.views.diagram_views {
            for (idx, seg) in view.segments.iter().enumerate() {
                if let DiagramViewSegment::StationBetween { segment } = seg {
                    if !project.railway.segments.contains_key(&segment.segment_id) {
                        report.push(Diagnostic::error(self.id(), self.description(), format!("DiagramViewSettings {id} references missing segment {}", segment.segment_id)).with_path(format!("views.diagram_views[{id}].segments[{idx}].segment.segment_id")));
                    }
                }
            }
        }
    }
}

fn check_station_ref(project: &WeaverailProject, report: &mut ValidationReport, rule: &dyn ValidationRule, station_id: weaverail_model::model::StationId, path: String, message: String) {
    if !project.railway.stations.contains_key(&station_id) {
        report.push(Diagnostic::error(rule.id(), rule.description(), message).with_path(path));
    }
}

fn check_track_ref(project: &WeaverailProject, report: &mut ValidationReport, rule: &dyn ValidationRule, track_id: weaverail_model::model::TrackId, path: String, message: String) {
    if !project.railway.tracks.contains_key(&track_id) {
        report.push(Diagnostic::error(rule.id(), rule.description(), message).with_path(path));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use weaverail_model::model::{StationId, Track, TrackId, id::WeaverailId};

    struct AlwaysWarnRule;
    impl ValidationRule for AlwaysWarnRule {
        fn id(&self) -> &'static str { "custom.always_warn" }
        fn description(&self) -> &'static str { "Custom warning rule" }
        fn default_level(&self) -> DiagnosticLevel { DiagnosticLevel::Warning }
        fn validate(&self, _project: &WeaverailProject, report: &mut ValidationReport) {
            report.push(Diagnostic::warning(self.id(), self.description(), "warn"));
        }
    }

    #[test]
    fn track_rules_are_split() {
        let mut project = WeaverailProject::default();
        let track_id = TrackId::new(WeaverailId::new(1));
        let missing_station = StationId::new(WeaverailId::new(99));
        project.railway.tracks.insert(track_id, Track::new(track_id, missing_station, " "));

        let report = validate_project(&project);
        assert!(report.diagnostics.iter().any(|d| d.rule_id == "track.name.not_empty"));
        assert!(report.diagnostics.iter().any(|d| d.rule_id == "track.station_id.exists"));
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
}
