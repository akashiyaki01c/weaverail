use weaverail_model::{
    event::EmitEventType,
    model::{
        WeaverailProject,
        station::{Station, StationId},
    },
};

use crate::command::{Command, CommandError, EventEmitter};

/// プロジェクトに駅を追加する操作
/// ID重複時にエラーを返す
#[derive(Clone, PartialEq, Debug, Default)]
pub struct AddStationCommand {
    station: Station,
}

impl AddStationCommand {
    pub fn new(station: Station) -> Self {
        Self { station }
    }
}

impl Command for AddStationCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        obj.railway.add_station(self.station.clone())?;
        emitter.emit(EmitEventType::StationAdded, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        obj.railway.delete_station(self.station.id)?;
        emitter.emit(EmitEventType::StationDeleted, "");
        Ok(())
    }
}

/// プロジェクトから駅を削除する操作
/// 対象駅が存在しない場合はエラーを返す
#[derive(Clone, PartialEq, Debug, Default)]
pub struct RemoveStationCommand {
    station_id: StationId,
    station: Option<Station>,
}

impl RemoveStationCommand {
    pub fn new(station_id: StationId) -> Self {
        Self {
            station_id,
            station: None,
        }
    }
}

impl Command for RemoveStationCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let station = obj.railway.delete_station(self.station_id)?;
        self.station = Some(station);
        emitter.emit(EmitEventType::StationDeleted, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        if let Some(station) = self.station.clone() {
            obj.railway.add_station(station)?;
        }
        emitter.emit(EmitEventType::StationAdded, "");
        Ok(())
    }
}

/// 指定駅の駅名を変更する操作
#[derive(Clone, PartialEq, Debug, Default)]
pub struct RenameStationCommand {
    station_id: StationId,
    old_name: Option<String>,
    new_name: String,
}

impl RenameStationCommand {
    pub fn new(station_id: StationId, new_name: &str) -> Self {
        Self {
            station_id,
            old_name: None,
            new_name: new_name.to_string(),
        }
    }
}

impl Command for RenameStationCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let station = obj
            .railway
            .stations
            .get_mut(&self.station_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        self.old_name = Some(station.name.to_string());
        station.name = self.new_name.clone();
        emitter.emit(EmitEventType::StationRenamed, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let station = obj
            .railway
            .stations
            .get_mut(&self.station_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        if let Some(name) = &self.old_name {
            station.name = name.clone();
        }
        emitter.emit(EmitEventType::StationRenamed, "");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use weaverail_model::{error::ModelError, model::id::WeaverailId};

    fn station_id(value: u32) -> StationId {
        StationId::new(WeaverailId::new(value))
    }

    fn station(value: u32, name: &str) -> Station {
        Station::new(station_id(value), name)
    }

    #[test]
    fn add_station_command_adds_and_removes() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let station = station(1, "梅田");
        let mut command = AddStationCommand::new(station.clone());

        command.redo(&mut root, &emitter).unwrap();
        assert_eq!(root.railway.stations[&station.id], station);

        command.undo(&mut root, &emitter).unwrap();
        assert!(root.railway.stations.is_empty());
    }

    #[test]
    fn add_station_command_rejects_duplicate_id() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let station = station(1, "梅田");
        root.railway.add_station(station.clone()).unwrap();

        let mut command = AddStationCommand::new(station);
        assert_eq!(
            command.redo(&mut root, &emitter),
            Err(CommandError::ModelError(ModelError::DuplicateKey))
        );
    }

    #[test]
    fn remove_station_command_restores_station_on_undo() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let station = station(1, "梅田");
        root.railway.add_station(station.clone()).unwrap();

        let mut command = RemoveStationCommand::new(station.id);
        command.redo(&mut root, &emitter).unwrap();
        assert!(root.railway.stations.is_empty());

        command.undo(&mut root, &emitter).unwrap();
        assert_eq!(root.railway.stations[&station.id], station);
    }

    #[test]
    fn remove_station_command_rejects_missing_station() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let mut command = RemoveStationCommand::new(station_id(99));

        assert_eq!(
            command.redo(&mut root, &emitter),
            Err(CommandError::ModelError(ModelError::ObjectNotFound))
        );
    }

    #[test]
    fn remove_station_command_undo_without_redo_is_noop() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let mut command = RemoveStationCommand::new(station_id(1));

        assert!(command.undo(&mut root, &emitter).is_ok());
        assert!(root.railway.stations.is_empty());
    }

    #[test]
    fn rename_station_command_restores_name() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let station = station(1, "旧駅名");
        root.railway.add_station(station.clone()).unwrap();

        let mut command = RenameStationCommand::new(station.id, "新駅名");
        command.redo(&mut root, &emitter).unwrap();
        assert_eq!(root.railway.stations[&station.id].name, "新駅名");

        command.undo(&mut root, &emitter).unwrap();
        assert_eq!(root.railway.stations[&station.id].name, "旧駅名");
    }

    #[test]
    fn rename_station_command_rejects_missing_station() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let mut command = RenameStationCommand::new(station_id(99), "新駅名");

        assert_eq!(
            command.redo(&mut root, &emitter),
            Err(CommandError::TargetObjectNotFound)
        );
        assert_eq!(
            command.undo(&mut root, &emitter),
            Err(CommandError::TargetObjectNotFound)
        );
    }
}
