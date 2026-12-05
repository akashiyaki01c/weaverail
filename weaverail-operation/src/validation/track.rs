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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation;
    use weaverail_model::model::{
        Station, Track, WeaverailProject, id::WeaverailId, station::StationId, track::TrackId,
    };

    #[test]
    fn track_validation_reports_missing_station_and_empty_name() {
        let mut project = WeaverailProject::default();
        let station_id = StationId::new(WeaverailId::new(1));
        let track_id = TrackId::new(WeaverailId::new(2));
        project
            .railway
            .tracks
            .insert(track_id, Track::new(track_id, station_id, ""));
        let report = validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::Track));
        let codes: Vec<_> = report.diagnostics.iter().map(|d| d.rule_id).collect();
        assert!(codes.contains(&"track.station_id.exists"));
        assert!(codes.contains(&"track.name.not_empty"));

        project
            .railway
            .add_station(Station::new(station_id, "梅田"))
            .unwrap();
        project.railway.tracks.get_mut(&track_id).unwrap().name = "1番線".to_string();
        assert!(
            validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::Track)).is_ok()
        );
    }
}
