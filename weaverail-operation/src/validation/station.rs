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
