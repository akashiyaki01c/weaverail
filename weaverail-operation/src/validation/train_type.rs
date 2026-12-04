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
