use super::{Diagnostic, ValidationReport, ValidationRule, ValidationScope};
use weaverail_model::{
    identity::{ObjectId, ObjectKind},
    project::WeaverailProject,
};

pub fn rules() -> Vec<Box<dyn ValidationRule>> {
    vec![
        Box::new(TrainNameNotEmptyRule),
        Box::new(TrainTimetableExistsRule),
        Box::new(TrainTemplateTrainExistsRule),
        Box::new(TrainTemplateStationExistsRule),
    ]
}

struct TrainNameNotEmptyRule;
impl ValidationRule for TrainNameNotEmptyRule {
    fn id(&self) -> &'static str {
        "train.name.not_empty"
    }
    fn description(&self) -> &'static str {
        "Train name must not be empty"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Train)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, train) in &project.railway.trains {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            if train.name.trim().is_empty() {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!("Train {id} name must not be empty"),
                    )
                    .with_path(format!("railway.trains[{id}].name")),
                );
            }
        }
    }
}

struct TrainTimetableExistsRule;
impl ValidationRule for TrainTimetableExistsRule {
    fn id(&self) -> &'static str {
        "train.timetable_id.exists"
    }
    fn description(&self) -> &'static str {
        "Train.timetable_id must reference an existing Timetable"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Train)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, train) in &project.railway.trains {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            if !project.railway.timetables.contains_key(&train.timetable_id) {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!(
                            "Train {id} references missing timetable {}",
                            train.timetable_id
                        ),
                    )
                    .with_path(format!("railway.trains[{id}].timetable_id")),
                );
            }
        }
    }
}

struct TrainTemplateTrainExistsRule;
impl ValidationRule for TrainTemplateTrainExistsRule {
    fn id(&self) -> &'static str {
        "train.template_train.exists"
    }
    fn description(&self) -> &'static str {
        "Train.template_segments must reference existing TemplateTrains"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Train)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, train) in &project.railway.trains {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            for (idx, seg) in train.template_segments.iter().enumerate() {
                if !project
                    .railway
                    .template_trains
                    .contains_key(&seg.template_train_id)
                {
                    report.push(
                        Diagnostic::error(
                            self.id(),
                            self.description(),
                            format!(
                                "Train {id} references missing template train {}",
                                seg.template_train_id
                            ),
                        )
                        .with_path(format!(
                            "railway.trains[{id}].template_segments[{idx}].template_train_id"
                        )),
                    );
                }
            }
        }
    }
}

struct TrainTemplateStationExistsRule;
impl ValidationRule for TrainTemplateStationExistsRule {
    fn id(&self) -> &'static str {
        "train.template_station.exists"
    }
    fn description(&self) -> &'static str {
        "Train.template_segments station references must exist"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::Train)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, train) in &project.railway.trains {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            for (idx, seg) in train.template_segments.iter().enumerate() {
                if !project.railway.stations.contains_key(&seg.start_station_id) {
                    report.push(
                        Diagnostic::error(
                            self.id(),
                            self.description(),
                            format!(
                                "Train {id} references missing station {}",
                                seg.start_station_id
                            ),
                        )
                        .with_path(format!(
                            "railway.trains[{id}].template_segments[{idx}].start_station_id"
                        )),
                    );
                }
                if !project.railway.stations.contains_key(&seg.end_station_id) {
                    report.push(
                        Diagnostic::error(
                            self.id(),
                            self.description(),
                            format!(
                                "Train {id} references missing station {}",
                                seg.end_station_id
                            ),
                        )
                        .with_path(format!(
                            "railway.trains[{id}].template_segments[{idx}].end_station_id"
                        )),
                    );
                }
            }
        }
    }
}
