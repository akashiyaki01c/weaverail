use super::{Diagnostic, ValidationReport, ValidationRule, ValidationScope};
use weaverail_model::{
    identity::{ObjectId, ObjectKind},
    project::WeaverailProject,
};

pub fn rules() -> Vec<Box<dyn ValidationRule>> {
    vec![
        Box::new(TemplateTrainNameNotEmptyRule),
        Box::new(TemplateTrainTypeExistsRule),
        Box::new(TemplateTrainStationExistsRule),
        Box::new(TemplateTrainTrackExistsRule),
        Box::new(TemplateTrainSegmentExistsRule),
    ]
}

struct TemplateTrainNameNotEmptyRule;
impl ValidationRule for TemplateTrainNameNotEmptyRule {
    fn id(&self) -> &'static str {
        "template_train.name.not_empty"
    }
    fn description(&self) -> &'static str {
        "TemplateTrain name must not be empty"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::TemplateTrain)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, train) in &project.railway.template_trains {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            if train.name.trim().is_empty() {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!("TemplateTrain {id} name must not be empty"),
                    )
                    .with_path(format!("railway.template_trains[{id}].name")),
                );
            }
        }
    }
}

struct TemplateTrainTypeExistsRule;
impl ValidationRule for TemplateTrainTypeExistsRule {
    fn id(&self) -> &'static str {
        "template_train.train_type_id.exists"
    }
    fn description(&self) -> &'static str {
        "TemplateTrain.train_type_id must reference an existing TrainType"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::TemplateTrain)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, train) in &project.railway.template_trains {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            if !project
                .railway
                .train_types
                .contains_key(&train.train_type_id)
            {
                report.push(
                    Diagnostic::error(
                        self.id(),
                        self.description(),
                        format!(
                            "TemplateTrain {id} references missing train type {}",
                            train.train_type_id
                        ),
                    )
                    .with_path(format!("railway.template_trains[{id}].train_type_id")),
                );
            }
        }
    }
}

struct TemplateTrainStationExistsRule;
impl ValidationRule for TemplateTrainStationExistsRule {
    fn id(&self) -> &'static str {
        "template_train.station.exists"
    }
    fn description(&self) -> &'static str {
        "TemplateTrain station references must exist"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::TemplateTrain)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, train) in &project.railway.template_trains {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            check_station(
                project,
                report,
                self,
                train.start_station.station_id,
                format!("railway.template_trains[{id}].start_station.station_id"),
                format!(
                    "TemplateTrain {id} references missing station {}",
                    train.start_station.station_id
                ),
            );
            for (idx, section) in train.segments.iter().enumerate() {
                check_station(
                    project,
                    report,
                    self,
                    section.station.station_id,
                    format!("railway.template_trains[{id}].segments[{idx}].station.station_id"),
                    format!(
                        "TemplateTrain {id} references missing station {}",
                        section.station.station_id
                    ),
                );
            }
        }
    }
}

struct TemplateTrainTrackExistsRule;
impl ValidationRule for TemplateTrainTrackExistsRule {
    fn id(&self) -> &'static str {
        "template_train.track.exists"
    }
    fn description(&self) -> &'static str {
        "TemplateTrain track references must exist"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::TemplateTrain)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, train) in &project.railway.template_trains {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            check_track(
                project,
                report,
                self,
                train.start_station.track_id,
                format!("railway.template_trains[{id}].start_station.track_id"),
                format!(
                    "TemplateTrain {id} references missing track {}",
                    train.start_station.track_id
                ),
            );
            for (idx, section) in train.segments.iter().enumerate() {
                check_track(
                    project,
                    report,
                    self,
                    section.station.track_id,
                    format!("railway.template_trains[{id}].segments[{idx}].station.track_id"),
                    format!(
                        "TemplateTrain {id} references missing track {}",
                        section.station.track_id
                    ),
                );
            }
        }
    }
}

struct TemplateTrainSegmentExistsRule;
impl ValidationRule for TemplateTrainSegmentExistsRule {
    fn id(&self) -> &'static str {
        "template_train.segment.exists"
    }
    fn description(&self) -> &'static str {
        "TemplateTrain segment references must exist"
    }
    fn applies_to(&self, scope: ValidationScope) -> bool {
        scope.includes_kind(ObjectKind::TemplateTrain)
    }
    fn validate(
        &self,
        project: &WeaverailProject,
        scope: ValidationScope,
        report: &mut ValidationReport,
    ) {
        for (id, train) in &project.railway.template_trains {
            if !scope.includes_object(ObjectId::from(*id)) {
                continue;
            }
            for (idx, section) in train.segments.iter().enumerate() {
                if !project
                    .railway
                    .segments
                    .contains_key(&section.segment.segment_id)
                {
                    report.push(
                        Diagnostic::error(
                            self.id(),
                            self.description(),
                            format!(
                                "TemplateTrain {id} references missing segment {}",
                                section.segment.segment_id
                            ),
                        )
                        .with_path(format!(
                            "railway.template_trains[{id}].segments[{idx}].segment.segment_id"
                        )),
                    );
                }
            }
        }
    }
}

fn check_station(
    project: &WeaverailProject,
    report: &mut ValidationReport,
    rule: &dyn ValidationRule,
    station_id: weaverail_model::model::StationId,
    path: String,
    message: String,
) {
    if !project.railway.stations.contains_key(&station_id) {
        report.push(Diagnostic::error(rule.id(), rule.description(), message).with_path(path));
    }
}
fn check_track(
    project: &WeaverailProject,
    report: &mut ValidationReport,
    rule: &dyn ValidationRule,
    track_id: weaverail_model::model::TrackId,
    path: String,
    message: String,
) {
    if !project.railway.tracks.contains_key(&track_id) {
        report.push(Diagnostic::error(rule.id(), rule.description(), message).with_path(path));
    }
}
