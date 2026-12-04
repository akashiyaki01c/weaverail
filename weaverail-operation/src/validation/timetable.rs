use super::{Diagnostic, ValidationReport, ValidationRule, ValidationScope};
use weaverail_model::{
    identity::{ObjectId, ObjectKind},
    project::WeaverailProject,
};

pub fn rules() -> Vec<Box<dyn ValidationRule>> {
    vec![Box::new(TimetableNameNotEmptyRule)]
}

struct TimetableNameNotEmptyRule;
impl ValidationRule for TimetableNameNotEmptyRule {
    fn id(&self) -> &'static str {
        "timetable.name.not_empty"
    }
    fn description(&self) -> &'static str {
        "Timetable name must not be empty"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Timetable)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, timetable) in &project.railway.timetables {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            if timetable.name.trim().is_empty() {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!("Timetable {id} name must not be empty"),
                    )
                    .with_path(format!("railway.timetables[{id}].name")),
                );
            }
        }
    }
}
