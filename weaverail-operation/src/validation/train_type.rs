use super::{Diagnostic, ValidationReport, ValidationRule, ValidationScope};
use weaverail_model::{
    identity::{ObjectId, ObjectKind},
    project::WeaverailProject,
};

pub fn rules() -> Vec<Box<dyn ValidationRule>> {
    vec![Box::new(TrainTypeNameNotEmptyRule)]
}

struct TrainTypeNameNotEmptyRule;
impl ValidationRule for TrainTypeNameNotEmptyRule {
    fn id(&self) -> &'static str {
        "train_type.name.not_empty"
    }
    fn description(&self) -> &'static str {
        "TrainType name must not be empty"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::TrainType)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, train_type) in &project.railway.train_types {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            if train_type.name.trim().is_empty() {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!("TrainType {id} name must not be empty"),
                    )
                    .with_path(format!("railway.train_types[{id}].name")),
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
        TrainType, WeaverailProject, id::WeaverailId, train_type::TrainTypeId,
    };

    #[test]
    fn train_type_name_must_not_be_empty() {
        let mut project = WeaverailProject::default();
        let id = TrainTypeId::new(WeaverailId::new(1));
        project
            .railway
            .add_train_type(TrainType::new(id, ""))
            .unwrap();
        let report =
            validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::TrainType));
        assert!(!report.is_ok());
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.rule_id == "train_type.name.not_empty")
        );

        project.railway.train_types.get_mut(&id).unwrap().name = "普通".to_string();
        assert!(
            validation::validate_scope(&project, ValidationScope::Kind(ObjectKind::TrainType))
                .is_ok()
        );
    }
}
