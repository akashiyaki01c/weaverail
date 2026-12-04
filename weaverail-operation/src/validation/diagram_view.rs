use super::{Diagnostic, ValidationReport, ValidationRule, ValidationScope};
use weaverail_model::{
    identity::{ObjectId, ObjectKind},
    model::DiagramViewSegment,
    project::WeaverailProject,
};

pub fn rules() -> Vec<Box<dyn ValidationRule>> {
    vec![
        Box::new(DiagramViewNameNotEmptyRule),
        Box::new(DiagramViewSegmentExistsRule),
    ]
}

struct DiagramViewNameNotEmptyRule;
impl ValidationRule for DiagramViewNameNotEmptyRule {
    fn id(&self) -> &'static str {
        "diagram_view.name.not_empty"
    }
    fn description(&self) -> &'static str {
        "DiagramViewSettings name must not be empty"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::DiagramViewSettings)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, view) in &project.views.diagram_views {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            if view.name.trim().is_empty() {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!("DiagramViewSettings {id} name must not be empty"),
                    )
                    .with_path(format!("views.diagram_views[{id}].name")),
                );
            }
        }
    }
}

struct DiagramViewSegmentExistsRule;
impl ValidationRule for DiagramViewSegmentExistsRule {
    fn id(&self) -> &'static str {
        "diagram_view.segment.exists"
    }
    fn description(&self) -> &'static str {
        "DiagramViewSettings segments must reference existing LineSegments"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::DiagramViewSettings)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, view) in &project.views.diagram_views {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            for (idx, seg) in view.segments.iter().enumerate() {
                if let DiagramViewSegment::StationBetween { segment } = seg {
                    if !project.railway.segments.contains_key(&segment.segment_id) {
                        report.push(
                            Diagnostic::error(
                                self.id(),
                                self.description(),
                                format!(
                                    "DiagramViewSettings {id} references missing segment {}",
                                    segment.segment_id
                                ),
                            )
                            .with_path(format!(
                                "views.diagram_views[{id}].segments[{idx}].segment.segment_id"
                            )),
                        );
                    }
                }
            }
        }
    }
}
