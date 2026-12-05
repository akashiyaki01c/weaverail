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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation;
    use weaverail_model::model::{
        Timetable, WeaverailProject, id::WeaverailId, timetable::TimetableId,
    };

    #[test]
    fn timetable_name_must_not_be_empty() {
        let mut project = WeaverailProject::default();
        let id = TimetableId::new(WeaverailId::new(1));
        project
            .railway
            .add_timetable(Timetable::new(id, ""))
            .unwrap();
        let report =
            validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::Timetable));
        assert!(!report.is_ok());
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.rule_id == "timetable.name.not_empty")
        );
        project.railway.timetables.get_mut(&id).unwrap().name = "平日".to_string();
        assert!(
            validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::Timetable))
                .is_ok()
        );
    }
}
