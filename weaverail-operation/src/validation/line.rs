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
