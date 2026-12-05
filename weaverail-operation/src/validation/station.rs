use super::{Diagnostic, ValidationReport, ValidationRule, ValidationScope};
use weaverail_model::{
    identity::{ObjectId, ObjectKind},
    project::WeaverailProject,
};

pub fn rules() -> Vec<Box<dyn ValidationRule>> {
    vec![Box::new(StationNameNotEmptyRule)]
}

struct StationNameNotEmptyRule;
impl ValidationRule for StationNameNotEmptyRule {
    fn id(&self) -> &'static str {
        "station.name.not_empty"
    }
    fn description(&self) -> &'static str {
        "Station name must not be empty"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Station)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, station) in &project.railway.stations {
            let oid = ObjectId::from(*id);
            if !scope.includes_object(oid) {
                continue;
            }
            if station.name.trim().is_empty() {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!("Station {id} name must not be empty"),
                    )
                    .with_path(format!("railway.stations[{id}].name")),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation;
    use weaverail_model::model::{Station, WeaverailProject, id::WeaverailId, station::StationId};

    #[test]
    fn station_name_must_not_be_empty() {
        let mut project = WeaverailProject::default();
        let id = StationId::new(WeaverailId::new(1));
        project.railway.add_station(Station::new(id, " ")).unwrap();
        let report =
            validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::Station));
        assert!(!report.is_ok());
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.rule_id == "station.name.not_empty")
        );

        project.railway.stations.get_mut(&id).unwrap().name = "梅田".to_string();
        let report =
            validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::Station));
        assert!(report.is_ok());
    }
}
