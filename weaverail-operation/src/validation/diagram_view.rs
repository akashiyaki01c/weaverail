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
                if let DiagramViewSegment::StationBetween { segment } = seg
                    && !project.railway.segments.contains_key(&segment.segment_id)
                {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation;
    use weaverail_model::model::{
        DiagramViewSegment, DiagramViewSettings, DiagramViewSettingsId, LineSegment, SegmentRef,
        Station, WeaverailProject, id::WeaverailId, line_segment::LineSegmentId,
        station::StationId,
    };

    #[test]
    fn diagram_view_validation_reports_name_scale_and_segment() {
        let mut project = WeaverailProject::default();
        let view_id = DiagramViewSettingsId::new(WeaverailId::new(1));
        let seg_id = LineSegmentId::new(WeaverailId::new(2));
        project.views.diagram_views.insert(
            view_id,
            DiagramViewSettings {
                id: view_id,
                name: "".to_string(),
                segments: vec![
                    DiagramViewSegment::Black { scale: 0.0 },
                    DiagramViewSegment::StationBetween {
                        segment: SegmentRef {
                            segment_id: seg_id,
                            is_reversed: false,
                        },
                    },
                ],
                properties: Default::default(),
            },
        );
        let report = validation::validate_scope(
            &project,
            ValidationScope::Kind(ObjectKind::DiagramViewSettings),
        );
        let codes: Vec<_> = report.diagnostics.iter().map(|d| d.rule_id).collect();
        assert!(codes.contains(&"diagram_view.name.not_empty"));
        assert!(codes.contains(&"diagram_view.segment.exists"));
        assert!(codes.contains(&"diagram_view.segment.exists"));

        let a = StationId::new(WeaverailId::new(10));
        let b = StationId::new(WeaverailId::new(11));
        project.railway.add_station(Station::new(a, "A")).unwrap();
        project.railway.add_station(Station::new(b, "B")).unwrap();
        project
            .railway
            .add_segment(LineSegment::new(seg_id, a, b))
            .unwrap();
        let view = project.views.diagram_views.get_mut(&view_id).unwrap();
        view.name = "標準".to_string();
        view.segments = vec![
            DiagramViewSegment::Black { scale: 1.0 },
            DiagramViewSegment::StationBetween {
                segment: SegmentRef {
                    segment_id: seg_id,
                    is_reversed: false,
                },
            },
        ];
        assert!(
            validation::validate_scope(
                &project,
                ValidationScope::Kind(ObjectKind::DiagramViewSettings)
            )
            .is_ok()
        );
    }
}
