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
