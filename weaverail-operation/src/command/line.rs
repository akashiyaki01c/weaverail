use weaverail_model::{
    event::EmitEventType,
    model::{
        WeaverailProject,
        line::{Line, LineId},
    },
};

use crate::command::{Command, CommandError, EventEmitter};

/// 路線追加操作
#[derive(Clone, PartialEq, Debug, Default)]
pub struct AddLineCommand {
    line: Line,
}

impl AddLineCommand {
    pub fn new(line: Line) -> Self {
        Self { line }
    }
}

impl Command for AddLineCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        obj.railway.add_line(self.line.clone())?;
        emitter.emit(EmitEventType::LineAdded, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        obj.railway.delete_line(self.line.id)?;
        emitter.emit(EmitEventType::LineDeleted, "");
        Ok(())
    }
}

/// 路線削除操作
#[derive(Clone, PartialEq, Debug, Default)]
pub struct RemoveLineCommand {
    line_id: LineId,
    line: Option<Line>,
}

impl RemoveLineCommand {
    pub fn new(line_id: LineId) -> Self {
        Self {
            line_id,
            line: None,
        }
    }
}

impl Command for RemoveLineCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let line = obj.railway.delete_line(self.line_id)?;
        self.line = Some(line);
        emitter.emit(EmitEventType::LineDeleted, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        if let Some(line) = self.line.clone() {
            obj.railway.add_line(line)?;
        }
        emitter.emit(EmitEventType::LineAdded, "");
        Ok(())
    }
}

/// 路線名変更操作
#[derive(Clone, PartialEq, Debug, Default)]
pub struct RenameLineCommand {
    line_id: LineId,
    old_name: Option<String>,
    new_name: String,
}

impl RenameLineCommand {
    pub fn new(line_id: LineId, new_name: &str) -> Self {
        Self {
            line_id,
            old_name: None,
            new_name: new_name.to_string(),
        }
    }
}

impl Command for RenameLineCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let line = obj
            .railway
            .lines
            .get_mut(&self.line_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        self.old_name = Some(line.name.to_string());
        line.name = self.new_name.clone();
        emitter.emit(EmitEventType::LineRenamed, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let line = obj
            .railway
            .lines
            .get_mut(&self.line_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        if let Some(name) = &self.old_name {
            line.name = name.clone();
        }
        emitter.emit(EmitEventType::LineRenamed, "");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use weaverail_model::{error::ModelError, model::id::WeaverailId};

    fn line_id(value: u32) -> LineId {
        LineId::new(WeaverailId::new(value))
    }

    fn line(value: u32, name: &str) -> Line {
        Line::new(line_id(value), name, &[])
    }

    #[test]
    fn add_line_command_adds_and_removes() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let line = line(1, "神明線");
        let mut command = AddLineCommand::new(line.clone());

        command.redo(&mut root, &emitter).unwrap();
        assert_eq!(root.railway.lines[&line.id], line);

        command.undo(&mut root, &emitter).unwrap();
        assert!(root.railway.lines.is_empty());
    }

    #[test]
    fn add_line_command_rejects_duplicate_id() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let line = line(1, "神明線");
        root.railway.add_line(line.clone()).unwrap();

        let mut command = AddLineCommand::new(line);
        assert_eq!(
            command.redo(&mut root, &emitter),
            Err(CommandError::ModelError(ModelError::DuplicateKey))
        );
    }

    #[test]
    fn remove_line_command_restores_line_on_undo() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let line = line(1, "神明線");
        root.railway.add_line(line.clone()).unwrap();

        let mut command = RemoveLineCommand::new(line.id);
        command.redo(&mut root, &emitter).unwrap();
        assert!(root.railway.lines.is_empty());

        command.undo(&mut root, &emitter).unwrap();
        assert_eq!(root.railway.lines[&line.id], line);
    }

    #[test]
    fn remove_line_command_rejects_missing_line() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let mut command = RemoveLineCommand::new(line_id(99));

        assert_eq!(
            command.redo(&mut root, &emitter),
            Err(CommandError::ModelError(ModelError::ObjectNotFound))
        );
    }

    #[test]
    fn remove_line_command_undo_without_redo_is_noop() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let mut command = RemoveLineCommand::new(line_id(1));

        assert!(command.undo(&mut root, &emitter).is_ok());
        assert!(root.railway.lines.is_empty());
    }

    #[test]
    fn rename_line_command_restores_name() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let line = line(1, "old");
        root.railway.add_line(line.clone()).unwrap();

        let mut command = RenameLineCommand::new(line.id, "new");
        command.redo(&mut root, &emitter).unwrap();
        assert_eq!(root.railway.lines[&line.id].name, "new");

        command.undo(&mut root, &emitter).unwrap();
        assert_eq!(root.railway.lines[&line.id].name, "old");
    }

    #[test]
    fn rename_line_command_rejects_missing_line() {
        let mut root = WeaverailProject::default();
        let emitter = crate::command::EmptyEventEmitter;
        let mut command = RenameLineCommand::new(line_id(99), "new");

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
