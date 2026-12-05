use super::{Diagnostic, ValidationReport, ValidationRule, ValidationScope};
use weaverail_model::{
    identity::{ObjectId, ObjectKind},
    project::WeaverailProject,
};

pub fn rules() -> Vec<Box<dyn ValidationRule>> {
    vec![
        Box::new(LineNameNotEmptyRule),
        Box::new(LineSegmentExistsRule),
    ]
}

struct LineNameNotEmptyRule;
impl ValidationRule for LineNameNotEmptyRule {
    fn id(&self) -> &'static str {
        "line.name.not_empty"
    }
    fn description(&self) -> &'static str {
        "Line name must not be empty"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Line)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, line) in &project.railway.lines {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            if line.name.trim().is_empty() {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!("Line {id} name must not be empty"),
                    )
                    .with_path(format!("railway.lines[{id}].name")),
                );
            }
        }
    }
}

struct LineSegmentExistsRule;
impl ValidationRule for LineSegmentExistsRule {
    fn id(&self) -> &'static str {
        "line.segment.exists"
    }
    fn description(&self) -> &'static str {
        "Line.segments must reference existing LineSegments"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Line)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, line) in &project.railway.lines {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            for (idx, seg_ref) in line.segments.iter().enumerate() {
                if !project.railway.segments.contains_key(&seg_ref.segment_id) {
                    report.push(
                        Diagnostic::error(
                            self.id(),
                            self.description(),
                            format!(
                                "Line {id} references missing segment {}",
                                seg_ref.segment_id
                            ),
                        )
                        .with_path(format!("railway.lines[{id}].segments[{idx}].segment_id")),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation;
    use weaverail_model::model::{
        Line, LineSegment, SegmentRef, Station, WeaverailProject, id::WeaverailId, line::LineId,
        line_segment::LineSegmentId, station::StationId,
    };

    #[test]
    fn line_validation_reports_name_and_missing_segment() {
        let mut project = WeaverailProject::default();
        let line_id = LineId::new(WeaverailId::new(1));
        let segment_id = LineSegmentId::new(WeaverailId::new(2));
        project
            .railway
            .add_line(Line::new(
                line_id,
                "",
                &[SegmentRef {
                    segment_id,
                    is_reversed: false,
                }],
            ))
            .unwrap();
        let report = validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::Line));
        let codes: Vec<_> = report.diagnostics.iter().map(|d| d.rule_id).collect();
        assert!(codes.contains(&"line.name.not_empty"));
        assert!(codes.contains(&"line.segment.exists"));

        let a = StationId::new(WeaverailId::new(10));
        let b = StationId::new(WeaverailId::new(11));
        project.railway.add_station(Station::new(a, "A")).unwrap();
        project.railway.add_station(Station::new(b, "B")).unwrap();
        project
            .railway
            .add_segment(LineSegment::new(segment_id, a, b))
            .unwrap();
        project.railway.lines.get_mut(&line_id).unwrap().name = "本線".to_string();
        assert!(
            validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::Line)).is_ok()
        );
    }
}
