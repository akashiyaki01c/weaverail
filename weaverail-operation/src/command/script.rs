use weaverail_model::{event::EmitEventType, model::WeaverailProject};

use super::{Command, CommandError, EventEmitter};

/// スクリプト実行全体を単一のUndo/Redo操作として記録するコマンド
#[derive(Clone, Debug)]
pub struct ScriptCommand {
    old_root_json: Vec<u8>,
    new_root_json: Vec<u8>,
}

impl ScriptCommand {
    pub fn new(old_root: WeaverailProject, new_root: WeaverailProject) -> Self {
        Self {
            old_root_json: serde_json::to_vec(&old_root).expect("WeaverailProject must serialize"),
            new_root_json: serde_json::to_vec(&new_root).expect("WeaverailProject must serialize"),
        }
    }
}

impl Command for ScriptCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        *obj =
            serde_json::from_slice(&self.new_root_json).map_err(|_| CommandError::Inconsistent)?;
        emitter.emit(EmitEventType::ScriptExecuted, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        *obj =
            serde_json::from_slice(&self.old_root_json).map_err(|_| CommandError::Inconsistent)?;
        emitter.emit(EmitEventType::ScriptExecuted, "");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use weaverail_model::model::{Station, id::WeaverailId, station::StationId};

    #[test]
    fn script_command_restores_previous_state() {
        let old_root = WeaverailProject::default();
        let mut new_root = WeaverailProject::default();
        let station = Station::new(StationId::new(WeaverailId::new(1)), "梅田");
        new_root.railway.add_station(station.clone()).unwrap();

        let mut command = ScriptCommand::new(old_root, new_root.clone());
        let mut target = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;

        command.redo(&mut target, &emitter).unwrap();
        assert_eq!(target, new_root);

        command.undo(&mut target, &emitter).unwrap();
        assert!(target.railway.stations.is_empty());
        assert!(target.railway.tracks.is_empty());
    }
}
