use weaverail_model::{
    event::EmitEventType,
    model::{
        TemplateTrainSegment, TemplateTrainStation, WeaverailProject,
        template_train::{TemplateTrain, TemplateTrainId, TemplateTrainSection},
    },
};

use crate::command::{Command, CommandError, EventEmitter};

/// テンプレート列車追加操作
#[derive(Clone, PartialEq, Debug, Default)]
pub struct AddTemplateTrainCommand {
    template_train: TemplateTrain,
}

impl AddTemplateTrainCommand {
    pub fn new(template_train: TemplateTrain) -> Self {
        Self { template_train }
    }
}

impl Command for AddTemplateTrainCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        obj.railway
            .add_template_train(self.template_train.clone())?;
        emitter.emit(EmitEventType::TemplateTrainAdded, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        obj.railway.delete_template_train(self.template_train.id)?;
        emitter.emit(EmitEventType::TemplateTrainDeleted, "");
        Ok(())
    }
}

/// テンプレート列車削除操作
#[derive(Clone, PartialEq, Debug, Default)]
pub struct RemoveTemplateTrainCommand {
    template_train_id: TemplateTrainId,
    template_train: Option<TemplateTrain>,
}

impl RemoveTemplateTrainCommand {
    pub fn new(template_train_id: TemplateTrainId) -> Self {
        Self {
            template_train_id,
            template_train: None,
        }
    }
}

impl Command for RemoveTemplateTrainCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let template_train = obj.railway.delete_template_train(self.template_train_id)?;
        self.template_train = Some(template_train);
        emitter.emit(EmitEventType::TemplateTrainDeleted, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        if let Some(template_train) = self.template_train.clone() {
            obj.railway.add_template_train(template_train)?;
        }
        emitter.emit(EmitEventType::TemplateTrainAdded, "");
        Ok(())
    }
}

/// テンプレート列車名変更操作。
///
/// 変更前の名前を保持するため、`undo`で元の名前へ戻せる。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct RenameTemplateTrainCommand {
    template_train_id: TemplateTrainId,
    old_name: Option<String>,
    new_name: String,
}

impl RenameTemplateTrainCommand {
    pub fn new(template_train_id: TemplateTrainId, new_name: &str) -> Self {
        Self {
            template_train_id,
            old_name: None,
            new_name: new_name.to_string(),
        }
    }
}

impl Command for RenameTemplateTrainCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let train = obj
            .railway
            .template_trains
            .get_mut(&self.template_train_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        self.old_name = Some(train.name.clone());
        train.name = self.new_name.clone();
        emitter.emit(EmitEventType::TemplateTrainAdded, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let train = obj
            .railway
            .template_trains
            .get_mut(&self.template_train_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        if let Some(name) = &self.old_name {
            train.name = name.clone();
        }
        emitter.emit(EmitEventType::TemplateTrainAdded, "");
        Ok(())
    }
}

/// テンプレート列車の開始駅情報を更新する操作。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct UpdateTemplateTrainStartStationCommand {
    template_train_id: TemplateTrainId,
    station: TemplateTrainStation,
    old_station: Option<TemplateTrainStation>,
}

impl UpdateTemplateTrainStartStationCommand {
    pub fn new(template_train_id: TemplateTrainId, station: TemplateTrainStation) -> Self {
        Self {
            template_train_id,
            station,
            old_station: None,
        }
    }
}

impl Command for UpdateTemplateTrainStartStationCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let (start_station_changed, has_segments) = {
            let train = obj
                .railway
                .template_trains
                .get(&self.template_train_id)
                .ok_or(CommandError::TargetObjectNotFound)?;
            (
                train.start_station.station_id != self.station.station_id,
                !train.segments.is_empty(),
            )
        };
        if start_station_changed && has_segments {
            return Err(CommandError::Message(
                "区間が存在するため開始駅は変更できません".to_string(),
            ));
        }
        let train = obj
            .railway
            .template_trains
            .get_mut(&self.template_train_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        self.old_station = Some(train.start_station.clone());
        train.start_station = self.station.clone();
        emitter.emit(EmitEventType::TemplateTrainAdded, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let train = obj
            .railway
            .template_trains
            .get_mut(&self.template_train_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        train.start_station = self.old_station.clone().ok_or(CommandError::Inconsistent)?;
        emitter.emit(EmitEventType::TemplateTrainAdded, "");
        Ok(())
    }
}

/// テンプレート列車区間の先頭追加操作。
///
/// モデルの接続検証を通した後、先頭へ区間を配置する。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct PushFrontTemplateTrainSegmentCommand {
    template_train_id: TemplateTrainId,
    segment: TemplateTrainSegment,
    station: TemplateTrainStation,
}

impl PushFrontTemplateTrainSegmentCommand {
    pub fn new(
        template_train_id: TemplateTrainId,
        segment: TemplateTrainSegment,
        station: TemplateTrainStation,
    ) -> Self {
        Self {
            template_train_id,
            segment,
            station,
        }
    }
}

impl Command for PushFrontTemplateTrainSegmentCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        obj.railway.push_front_template_segment(
            self.template_train_id,
            self.segment.clone(),
            self.station.clone(),
        )?;
        emitter.emit(EmitEventType::TemplateTrainSegmentPushed, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let train = obj
            .railway
            .template_trains
            .get_mut(&self.template_train_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        if train.segments.first().map(|section| section.segment.id) != Some(self.segment.id) {
            return Err(CommandError::Inconsistent);
        }
        train.segments.remove(0);
        emitter.emit(EmitEventType::TemplateTrainSegmentPoped, "");
        Ok(())
    }
}

/// テンプレート列車の末尾区間削除操作。
///
/// 削除した区間全体を保持し、`undo`で末尾へ復元する。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct PopBackTemplateTrainSegmentCommand {
    template_train_id: TemplateTrainId,
    section: Option<TemplateTrainSection>,
}

impl PopBackTemplateTrainSegmentCommand {
    pub fn new(template_train_id: TemplateTrainId) -> Self {
        Self {
            template_train_id,
            section: None,
        }
    }
}

impl Command for PopBackTemplateTrainSegmentCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let section = obj
            .railway
            .template_trains
            .get(&self.template_train_id)
            .and_then(|train| train.segments.last())
            .cloned()
            .ok_or(CommandError::TargetObjectNotFound)?;
        obj.railway
            .pop_back_template_segment(self.template_train_id)?;
        self.section = Some(section);
        emitter.emit(EmitEventType::TemplateTrainSegmentPoped, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let section = self.section.clone().ok_or(CommandError::Inconsistent)?;
        let train = obj
            .railway
            .template_trains
            .get_mut(&self.template_train_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        train.segments.push(section);
        emitter.emit(EmitEventType::TemplateTrainSegmentPushed, "");
        Ok(())
    }
}

/// テンプレート列車の先頭区間削除操作。
///
/// 削除した区間全体を保持し、`undo`で先頭へ復元する。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct PopFrontTemplateTrainSegmentCommand {
    template_train_id: TemplateTrainId,
    section: Option<TemplateTrainSection>,
}

impl PopFrontTemplateTrainSegmentCommand {
    pub fn new(template_train_id: TemplateTrainId) -> Self {
        Self {
            template_train_id,
            section: None,
        }
    }
}

impl Command for PopFrontTemplateTrainSegmentCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let section = obj
            .railway
            .template_trains
            .get(&self.template_train_id)
            .and_then(|train| train.segments.first())
            .cloned()
            .ok_or(CommandError::TargetObjectNotFound)?;
        obj.railway
            .pop_front_template_segment(self.template_train_id)?;
        self.section = Some(section);
        emitter.emit(EmitEventType::TemplateTrainSegmentPoped, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let section = self.section.clone().ok_or(CommandError::Inconsistent)?;
        let train = obj
            .railway
            .template_trains
            .get_mut(&self.template_train_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        train.segments.insert(0, section);
        emitter.emit(EmitEventType::TemplateTrainSegmentPushed, "");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use weaverail_model::model::id::WeaverailId;

    #[test]
    fn rename_template_train_command_restores_name() {
        let mut root = WeaverailProject::default();
        let id = TemplateTrainId::new(WeaverailId::new(1));
        root.railway
            .add_template_train(TemplateTrain {
                id,
                name: "up".to_string(),
                ..Default::default()
            })
            .unwrap();
        let mut command = RenameTemplateTrainCommand::new(id, "down");
        command
            .redo(&mut root, &crate::command::EmptyEventEmitter)
            .unwrap();
        assert_eq!(root.railway.template_trains[&id].name, "down");
        command
            .undo(&mut root, &crate::command::EmptyEventEmitter)
            .unwrap();
        assert_eq!(root.railway.template_trains[&id].name, "up");
    }

    #[test]
    fn rename_template_train_command_handles_missing_train() {
        let mut root = WeaverailProject::default();
        let invalid_id = TemplateTrainId::new(WeaverailId::new(99));
        let mut command = RenameTemplateTrainCommand::new(invalid_id, "new");
        assert_eq!(
            command.redo(&mut root, &crate::command::EmptyEventEmitter),
            Err(CommandError::TargetObjectNotFound)
        );
    }

    struct Fixture {
        root: WeaverailProject,
        station_a: weaverail_model::model::station::StationId,
        station_b: weaverail_model::model::station::StationId,
        segment_ab: weaverail_model::model::line_segment::LineSegmentId,
        train_id: TemplateTrainId,
    }

    fn template_station(
        id: u32,
        station_id: weaverail_model::model::station::StationId,
    ) -> TemplateTrainStation {
        TemplateTrainStation {
            id: weaverail_model::model::template_train::TemplateTrainStationId::new(
                WeaverailId::new(id),
            ),
            station_id,
            ..Default::default()
        }
    }

    fn template_segment(
        id: u32,
        segment_id: weaverail_model::model::line_segment::LineSegmentId,
        is_reversed: bool,
    ) -> TemplateTrainSegment {
        TemplateTrainSegment {
            id: weaverail_model::model::template_train::TemplateTrainSegmentId::new(
                WeaverailId::new(id),
            ),
            segment_id,
            is_reversed,
            ..Default::default()
        }
    }

    fn fixture() -> Fixture {
        use weaverail_model::model::{
            LineSegment, Station, line_segment::LineSegmentId, station::StationId,
        };

        let mut root = WeaverailProject::default();
        let station_a = StationId::new(WeaverailId::new(1));
        let station_b = StationId::new(WeaverailId::new(2));
        let segment_ab = LineSegmentId::new(WeaverailId::new(10));
        root.railway
            .add_station(Station::new(station_a, "A"))
            .unwrap();
        root.railway
            .add_station(Station::new(station_b, "B"))
            .unwrap();
        root.railway
            .add_segment(LineSegment::new(segment_ab, station_a, station_b))
            .unwrap();

        let train_id = TemplateTrainId::new(WeaverailId::new(20));
        root.railway
            .add_template_train(TemplateTrain {
                id: train_id,
                name: "上り".to_string(),
                start_station: template_station(1, station_a),
                ..Default::default()
            })
            .unwrap();

        Fixture {
            root,
            station_a,
            station_b,
            segment_ab,
            train_id,
        }
    }

    fn push_ab(f: &mut Fixture) {
        let mut command = PushFrontTemplateTrainSegmentCommand::new(
            f.train_id,
            template_segment(1, f.segment_ab, true),
            template_station(2, f.station_b),
        );
        command
            .redo(&mut f.root, &crate::command::EmptyEventEmitter)
            .unwrap();
    }

    fn referencing_train(f: &mut Fixture, station_id: weaverail_model::model::station::StationId) {
        use weaverail_model::model::{TemplateSegment, TimetableId, Train, TrainId};

        let mut train = Train::new(
            TrainId::new(WeaverailId::new(30)),
            TimetableId::new(WeaverailId::new(40)),
        );
        train.template_segments.push(TemplateSegment {
            template_train_id: f.train_id,
            start_station_id: station_id,
            end_station_id: f.station_b,
        });
        f.root.railway.add_train(train).unwrap();
    }

    #[test]
    fn add_and_remove_template_train_commands_roundtrip() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let train = TemplateTrain {
            id: TemplateTrainId::new(WeaverailId::new(1)),
            name: "下り".to_string(),
            ..Default::default()
        };

        let mut add = AddTemplateTrainCommand::new(train.clone());
        add.redo(&mut root, &emitter).unwrap();
        assert_eq!(root.railway.template_trains[&train.id], train);
        add.undo(&mut root, &emitter).unwrap();
        assert!(root.railway.template_trains.is_empty());

        root.railway.add_template_train(train.clone()).unwrap();
        let mut remove = RemoveTemplateTrainCommand::new(train.id);
        remove.redo(&mut root, &emitter).unwrap();
        assert!(root.railway.template_trains.is_empty());
        remove.undo(&mut root, &emitter).unwrap();
        assert_eq!(root.railway.template_trains[&train.id], train);
    }

    #[test]
    fn add_template_train_command_rejects_duplicate_id() {
        let mut f = fixture();
        let emitter = crate::command::EmptyEventEmitter;
        let train = f.root.railway.template_trains[&f.train_id].clone();
        let mut command = AddTemplateTrainCommand::new(train);
        assert_eq!(
            command.redo(&mut f.root, &emitter),
            Err(CommandError::ModelError(
                weaverail_model::error::ModelError::DuplicateKey
            ))
        );
    }

    #[test]
    fn remove_template_train_command_rejects_missing_train() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let mut command =
            RemoveTemplateTrainCommand::new(TemplateTrainId::new(WeaverailId::new(99)));
        assert_eq!(
            command.redo(&mut root, &emitter),
            Err(CommandError::ModelError(
                weaverail_model::error::ModelError::ObjectNotFound
            ))
        );
        assert!(command.undo(&mut root, &emitter).is_ok());
    }

    #[test]
    fn update_template_train_start_station_updates_and_undoes() {
        let mut f = fixture();
        let emitter = crate::command::EmptyEventEmitter;
        let new_station = template_station(9, f.station_a);
        let mut command = UpdateTemplateTrainStartStationCommand::new(f.train_id, new_station.clone());

        command.redo(&mut f.root, &emitter).unwrap();
        assert_eq!(f.root.railway.template_trains[&f.train_id].start_station, new_station);

        command.undo(&mut f.root, &emitter).unwrap();
        assert_eq!(f.root.railway.template_trains[&f.train_id].start_station.station_id, f.station_a);
    }

    #[test]
    fn update_template_train_start_station_rejects_when_segments_exist() {
        let mut f = fixture();
        let emitter = crate::command::EmptyEventEmitter;
        f.root.railway.push_back_template_segment(
            f.train_id,
            template_segment(1, f.segment_ab, false),
            template_station(2, f.station_b),
        ).unwrap();
        let mut command = UpdateTemplateTrainStartStationCommand::new(f.train_id, template_station(9, f.station_b));
        assert_eq!(
            command.redo(&mut f.root, &emitter),
            Err(CommandError::Message("区間が存在するため開始駅は変更できません".to_string()))
        );
    }

    #[test]
    fn push_front_template_segment_adds_and_undoes() {
        let mut f = fixture();
        let emitter = crate::command::EmptyEventEmitter;
        let station = template_station(2, f.station_b);
        let mut command = PushFrontTemplateTrainSegmentCommand::new(
            f.train_id,
            template_segment(1, f.segment_ab, true),
            station.clone(),
        );

        command.redo(&mut f.root, &emitter).unwrap();
        let sections = &f.root.railway.template_trains[&f.train_id].segments;
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].station, station);

        command.undo(&mut f.root, &emitter).unwrap();
        assert!(
            f.root.railway.template_trains[&f.train_id]
                .segments
                .is_empty()
        );
    }

    #[test]
    fn push_front_template_segment_rejects_disconnected_segment() {
        use weaverail_model::model::{LineSegment, line_segment::LineSegmentId};

        let mut f = fixture();
        f.root
            .railway
            .add_segment(LineSegment::new(
                LineSegmentId::new(WeaverailId::new(11)),
                f.station_b,
                f.station_b,
            ))
            .unwrap();
        let mut command = PushFrontTemplateTrainSegmentCommand::new(
            f.train_id,
            template_segment(1, LineSegmentId::new(WeaverailId::new(11)), false),
            template_station(2, f.station_b),
        );
        assert_eq!(
            command.redo(&mut f.root, &crate::command::EmptyEventEmitter),
            Err(CommandError::ModelError(
                weaverail_model::error::ModelError::Error
            ))
        );
    }

    #[test]
    fn push_front_template_segment_undo_checks_train_and_section() {
        let mut f = fixture();
        let emitter = crate::command::EmptyEventEmitter;

        let mut missing = PushFrontTemplateTrainSegmentCommand::new(
            TemplateTrainId::new(WeaverailId::new(99)),
            template_segment(1, f.segment_ab, true),
            template_station(2, f.station_b),
        );
        assert_eq!(
            missing.undo(&mut f.root, &emitter),
            Err(CommandError::TargetObjectNotFound)
        );

        let mut inconsistent = PushFrontTemplateTrainSegmentCommand::new(
            f.train_id,
            template_segment(1, f.segment_ab, true),
            template_station(2, f.station_b),
        );
        assert_eq!(
            inconsistent.undo(&mut f.root, &emitter),
            Err(CommandError::Inconsistent)
        );

        push_ab(&mut f);
        inconsistent.segment = template_segment(99, f.segment_ab, true);
        assert_eq!(
            inconsistent.undo(&mut f.root, &emitter),
            Err(CommandError::Inconsistent)
        );
    }

    #[test]
    fn pop_back_template_segment_roundtrips() {
        let mut f = fixture();
        push_ab(&mut f);
        let emitter = crate::command::EmptyEventEmitter;
        let before = f.root.railway.template_trains[&f.train_id].segments.clone();
        let mut command = PopBackTemplateTrainSegmentCommand::new(f.train_id);

        command.redo(&mut f.root, &emitter).unwrap();
        assert!(
            f.root.railway.template_trains[&f.train_id]
                .segments
                .is_empty()
        );
        command.undo(&mut f.root, &emitter).unwrap();
        assert_eq!(f.root.railway.template_trains[&f.train_id].segments, before);
    }

    #[test]
    fn pop_commands_reject_empty_and_unprepared_state() {
        let mut f = fixture();
        let emitter = crate::command::EmptyEventEmitter;

        let mut pop_back = PopBackTemplateTrainSegmentCommand::new(f.train_id);
        assert_eq!(
            pop_back.redo(&mut f.root, &emitter),
            Err(CommandError::TargetObjectNotFound)
        );
        let mut pop_front = PopFrontTemplateTrainSegmentCommand::new(f.train_id);
        assert_eq!(
            pop_front.redo(&mut f.root, &emitter),
            Err(CommandError::TargetObjectNotFound)
        );
        assert_eq!(
            pop_back.undo(&mut f.root, &emitter),
            Err(CommandError::Inconsistent)
        );
        assert_eq!(
            pop_front.undo(&mut f.root, &emitter),
            Err(CommandError::Inconsistent)
        );
    }

    #[test]
    fn pop_commands_reject_referenced_stations() {
        let mut f = fixture();
        push_ab(&mut f);
        let station_b = f.station_b;
        referencing_train(&mut f, station_b);
        let mut pop_back = PopBackTemplateTrainSegmentCommand::new(f.train_id);
        assert_eq!(
            pop_back.redo(&mut f.root, &crate::command::EmptyEventEmitter),
            Err(CommandError::ModelError(
                weaverail_model::error::ModelError::ExternalReferenced
            ))
        );

        let mut f = fixture();
        push_ab(&mut f);
        let station_a = f.station_a;
        referencing_train(&mut f, station_a);
        let mut pop_front = PopFrontTemplateTrainSegmentCommand::new(f.train_id);
        assert_eq!(
            pop_front.redo(&mut f.root, &crate::command::EmptyEventEmitter),
            Err(CommandError::ModelError(
                weaverail_model::error::ModelError::ExternalReferenced
            ))
        );
    }

    #[test]
    fn pop_front_template_segment_roundtrips() {
        let mut f = fixture();
        push_ab(&mut f);
        let emitter = crate::command::EmptyEventEmitter;
        let before = f.root.railway.template_trains[&f.train_id].segments.clone();
        let mut command = PopFrontTemplateTrainSegmentCommand::new(f.train_id);

        command.redo(&mut f.root, &emitter).unwrap();
        assert!(
            f.root.railway.template_trains[&f.train_id]
                .segments
                .is_empty()
        );
        command.undo(&mut f.root, &emitter).unwrap();
        assert_eq!(f.root.railway.template_trains[&f.train_id].segments, before);
    }
}
