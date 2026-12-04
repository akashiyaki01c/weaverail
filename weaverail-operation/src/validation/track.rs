use weaverail_model::{
    identity::{ObjectId, ObjectKind},
    project::WeaverailProject,
};

use super::{Diagnostic, ValidationReport, ValidationRule, ValidationScope};

pub fn rules() -> Vec<Box<dyn ValidationRule>> {
    vec![
        Box::new(TrackNameNotEmptyRule),
        Box::new(TrackStationExistsRule),
    ]
}

struct TrackNameNotEmptyRule;
impl ValidationRule for TrackNameNotEmptyRule {
    fn id(&self) -> &'static str {
        "track.name.not_empty"
    }
    fn description(&self) -> &'static str {
        "Track name must not be empty"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Track)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, track) in &project.railway.tracks {
            let oid = ObjectId::from(*id);
            if !scope.includes_object(oid) {
                continue;
            }
            if track.name.trim().is_empty() {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!("Track {id} name must not be empty"),
                    )
                    .with_path(format!("railway.tracks[{id}].name")),
                );
            }
        }
    }
}

struct TrackStationExistsRule;
impl ValidationRule for TrackStationExistsRule {
    fn id(&self) -> &'static str {
        "track.station_id.exists"
    }
    fn description(&self) -> &'static str {
        "Track.station_id must reference an existing Station"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Track)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, track) in &project.railway.tracks {
            let oid = ObjectId::from(*id);
            if !scope.includes_object(oid) {
                continue;
            }
            if !project.railway.stations.contains_key(&track.station_id) {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!("Track {id} references missing station {}", track.station_id),
                    )
                    .with_path(format!("railway.tracks[{id}].station_id")),
                );
            }
        }
    }
}
