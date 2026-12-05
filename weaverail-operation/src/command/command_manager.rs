use weaverail_model::model::WeaverailProject;

use super::{Command, CommandError, EventEmitter};

/// コマンド実行と Undo/Redo 履歴を管理する
///
/// `project` が現在の正規状態を保持する
/// コマンド適用に成功した場合のみ履歴と `project.version` を更新する
pub struct CommandManager {
    /// 現在のプロジェクト状態
    pub project: WeaverailProject,
    undo_stack: Vec<Box<dyn Command>>,
    redo_stack: Vec<Box<dyn Command>>,
    /// コマンド実行時にイベントを通知する emitter
    pub emitter: Box<dyn EventEmitter>,
    /// 現在開いているファイルパス（未保存の新規プロジェクトは None）
    pub file_path: Option<std::path::PathBuf>,
    /// 最後に保存した時点の version
    pub saved_version: u32,
}

impl CommandManager {
    /// 空のプロジェクトと履歴を持つ `CommandManager` を作成する
    pub fn new(emitter: Box<dyn EventEmitter>) -> Self {
        Self {
            emitter,
            project: WeaverailProject::default(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            file_path: None,
            saved_version: 0,
        }
    }

    /// コマンドを実行する
    ///
    /// `redo` が成功した場合、Undo スタックへ積み Redo スタックを消去する
    /// 失敗したコマンドは履歴に積まない
    pub fn execute(&mut self, mut cmd: Box<dyn Command>) -> Result<(), CommandError> {
        cmd.redo(&mut self.project, self.emitter.as_ref())?;
        self.undo_stack.push(cmd);
        self.redo_stack.clear();
        self.bump_version();
        Ok(())
    }

    /// 直前のコマンドを取り消す
    ///
    /// 履歴がない場合は `None` を返す
    pub fn undo(&mut self) -> Option<Result<(), CommandError>> {
        if let Some(mut cmd) = self.undo_stack.pop() {
            let result = cmd.undo(&mut self.project, self.emitter.as_ref());
            self.redo_stack.push(cmd);
            if result.is_ok() {
                self.project.version = self.project.version.saturating_sub(1);
            }
            return Some(result);
        }
        None
    }

    /// 取り消したコマンドを再実行する
    ///
    /// 履歴がない場合は `None` を返す
    pub fn redo(&mut self) -> Option<Result<(), CommandError>> {
        if let Some(mut cmd) = self.redo_stack.pop() {
            let result = cmd.redo(&mut self.project, self.emitter.as_ref());
            self.undo_stack.push(cmd);
            if result.is_ok() {
                self.bump_version();
            }
            return Some(result);
        }
        None
    }

    /// プロジェクトバージョンを進める
    fn bump_version(&mut self) {
        self.project.version = self.project.version.wrapping_add(1);
    }

    /// プロジェクトを置き換え、履歴を消去する
    pub fn load_project(&mut self, project: WeaverailProject, file_path: Option<std::path::PathBuf>) {
        self.project = project;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.saved_version = self.project.version;
        self.file_path = file_path;
    }

    /// 現在の状態を保存済みとして記録する
    pub fn mark_saved(&mut self, file_path: Option<std::path::PathBuf>) {
        if let Some(path) = file_path {
            self.file_path = Some(path);
        }
        self.saved_version = self.project.version;
    }

    /// 未保存の変更があるか
    pub fn is_dirty(&self) -> bool {
        self.project.version != self.saved_version
    }

    /// Undo 可能かを返す
    pub fn undoable(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Redo 可能かを返す
    pub fn redoable(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{
        CommandError, EmptyEventEmitter,
        station::{AddStationCommand, RemoveStationCommand},
    };
    use weaverail_model::{
        error::ModelError,
        event::EmitEventType,
        model::{Station, WeaverailProject, id::WeaverailId, station::StationId},
    };

    fn station(id: u32) -> Station {
        Station::new(StationId::new(WeaverailId::new(id)), "駅")
    }

    struct CountingEmitter(std::sync::Mutex<Vec<EmitEventType>>);
    impl CountingEmitter {
        fn new() -> Self {
            Self(std::sync::Mutex::new(Vec::new()))
        }
    }
    impl EventEmitter for CountingEmitter {
        fn emit(&self, event: EmitEventType, _payload: &str) {
            self.0.lock().unwrap().push(event);
        }
    }

    struct FailingCommand;
    impl Command for FailingCommand {
        fn redo(
            &mut self,
            _obj: &mut WeaverailProject,
            _emitter: &dyn EventEmitter,
        ) -> Result<(), CommandError> {
            Err(CommandError::ModelError(ModelError::ObjectNotFound))
        }
        fn undo(
            &mut self,
            _obj: &mut WeaverailProject,
            _emitter: &dyn EventEmitter,
        ) -> Result<(), CommandError> {
            Ok(())
        }
    }

    #[test]
    fn new_starts_empty() {
        let manager = CommandManager::new(Box::new(EmptyEventEmitter));
        assert!(manager.project.railway.stations.is_empty());
        assert!(!manager.undoable());
        assert!(!manager.redoable());
        assert_eq!(manager.project.version, 0);
    }

    #[test]
    fn execute_undo_redo_manage_history_and_version() {
        let mut manager = CommandManager::new(Box::new(EmptyEventEmitter));
        manager.execute(Box::new(AddStationCommand::new(station(1)))).unwrap();

        assert!(manager.undoable());
        assert!(!manager.redoable());
        assert_eq!(manager.project.railway.stations.len(), 1);
        assert_eq!(manager.project.version, 1);

        let undo = manager.undo().unwrap();
        assert!(undo.is_ok());
        assert!(!manager.undoable());
        assert!(manager.redoable());
        assert!(manager.project.railway.stations.is_empty());
        assert_eq!(manager.project.version, 0);

        let redo = manager.redo().unwrap();
        assert!(redo.is_ok());
        assert!(manager.undoable());
        assert!(!manager.redoable());
        assert_eq!(manager.project.railway.stations.len(), 1);
        assert_eq!(manager.project.version, 1);
    }

    #[test]
    fn execute_clears_redo_stack() {
        let mut manager = CommandManager::new(Box::new(EmptyEventEmitter));
        manager.execute(Box::new(AddStationCommand::new(station(1)))).unwrap();
        manager.undo();
        assert!(manager.redoable());

        manager.execute(Box::new(AddStationCommand::new(station(2)))).unwrap();
        assert!(!manager.redoable());
        assert_eq!(manager.project.railway.stations.len(), 1);
        assert!(
            manager
                .project
                .railway
                .stations
                .contains_key(&StationId::new(WeaverailId::new(2)))
        );
    }

    #[test]
    fn failed_command_is_not_recorded() {
        let mut manager = CommandManager::new(Box::new(EmptyEventEmitter));
        let result = manager.execute(Box::new(FailingCommand));
        assert_eq!(result, Err(CommandError::ModelError(ModelError::ObjectNotFound)));
        assert!(!manager.undoable());
        assert_eq!(manager.project.version, 0);
    }

    #[test]
    fn undo_and_redo_return_none_when_empty() {
        let mut manager = CommandManager::new(Box::new(EmptyEventEmitter));
        assert!(manager.undo().is_none());
        assert!(manager.redo().is_none());
    }

    #[test]
    fn command_error_is_propagated_from_history() {
        let mut manager = CommandManager::new(Box::new(EmptyEventEmitter));
        // Remove a station that does not exist: redo fails, so it is not recorded.
        let err = manager.execute(Box::new(RemoveStationCommand::new(StationId::new(
            WeaverailId::new(99),
        ))));
        assert!(err.is_err());
        assert!(!manager.undoable());
    }

    #[test]
    fn emitter_is_called_by_commands() {
        let emitter = Box::new(CountingEmitter::new());
        // keep a raw pointer for inspection through Arc-like pattern by using a separate check:
        // easier to use a shared emitter via Arc in test; but trait needs Box. Use std::sync::Arc.
        struct ArcEmitter(std::sync::Arc<std::sync::Mutex<Vec<EmitEventType>>>);
        impl EventEmitter for ArcEmitter {
            fn emit(&self, event: EmitEventType, _payload: &str) {
                self.0.lock().unwrap().push(event);
            }
        }
        let events = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut manager = CommandManager::new(Box::new(ArcEmitter(events.clone())));
        manager.execute(Box::new(AddStationCommand::new(station(1)))).unwrap();
        assert_eq!(*events.lock().unwrap(), vec![EmitEventType::StationAdded]);
        let _ = emitter;
    }
}
