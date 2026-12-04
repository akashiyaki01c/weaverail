use super::{Diagnostic, DiagnosticLevel, ValidationReport, ValidationRule, ValidationScope};
use weaverail_model::{
    identity::{ObjectId, ObjectKind},
    project::WeaverailProject,
};

pub fn rules() -> Vec<Box<dyn ValidationRule>> {
    vec![
        Box::new(SegmentEndpointsExistRule),
        Box::new(SegmentEndpointsDistinctRule),
    ]
}

struct SegmentEndpointsExistRule;
impl ValidationRule for SegmentEndpointsExistRule {
    fn id(&self) -> &'static str {
        "segment.endpoint.exists"
    }
    fn description(&self) -> &'static str {
        "LineSegment endpoints must reference existing Stations"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Segment)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, segment) in &project.railway.segments {
            let oid = ObjectId::from(*id);
            if !scope.includes_object(oid) {
                continue;
            }
            if !project
                .railway
                .stations
                .contains_key(&segment.start_station)
            {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!(
                            "Segment {id} references missing start station {}",
                            segment.start_station
                        ),
                    )
                    .with_path(format!("railway.segments[{id}].start_station")),
                );
            }
            if !project.railway.stations.contains_key(&segment.end_station) {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!(
                            "Segment {id} references missing end station {}",
                            segment.end_station
                        ),
                    )
                    .with_path(format!("railway.segments[{id}].end_station")),
                );
            }
        }
    }
}

struct SegmentEndpointsDistinctRule;
impl ValidationRule for SegmentEndpointsDistinctRule {
    fn id(&self) -> &'static str {
        "segment.endpoint.distinct"
    }
    fn description(&self) -> &'static str {
        "LineSegment start and end stations should be different"
    }
    fn default_level(&self) -> DiagnosticLevel {
        DiagnosticLevel::Warning
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Segment)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, segment) in &project.railway.segments {
            let oid = ObjectId::from(*id);
            if !scope.includes_object(oid) {
                continue;
            }
            if segment.start_station == segment.end_station {
                report.push(
                    Diagnostic::warning(
                        self.id(),
                        self.description(),
                        format!(
                            "Segment {id} has identical start and end station {}",
                            segment.start_station
                        ),
                    )
                    .with_path(format!("railway.segments[{id}]")),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation;
    use weaverail_model::model::{
        LineSegment, Station, WeaverailProject, id::WeaverailId, line_segment::LineSegmentId,
        station::StationId,
    };

    #[test]
    fn line_segment_validation_reports_missing_endpoints_and_self_loop() {
        let mut project = WeaverailProject::default();
        let a = StationId::new(WeaverailId::new(1));
        let seg_id = LineSegmentId::new(WeaverailId::new(2));
        project
            .railway
            .segments
            .insert(seg_id, LineSegment::new(seg_id, a, a));
        let report =
            validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::Segment));
        let codes: Vec<_> = report.diagnostics.iter().map(|d| d.rule_id).collect();
        assert!(codes.contains(&"segment.endpoint.distinct"));
        assert!(codes.contains(&"segment.endpoint.exists"));
        // self-loop is warning only
        assert!(
            report
                .warnings()
                .any(|d| d.rule_id == "segment.endpoint.distinct")
        );
        assert!(codes.contains(&"segment.endpoint.exists"));
        // self-loop is warning only
        assert!(
            report
                .warnings()
                .any(|d| d.rule_id == "segment.endpoint.distinct")
        );

        let b = StationId::new(WeaverailId::new(3));
        project.railway.add_station(Station::new(a, "A")).unwrap();
        project.railway.add_station(Station::new(b, "B")).unwrap();
        project
            .railway
            .segments
            .get_mut(&seg_id)
            .unwrap()
            .end_station = b;
        assert!(
            validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::Segment))
                .is_ok()
        );
    }
}
