use weaverail_model::model::WeaverailProject;

use super::{Command, CommandError, EventEmitter};

/// モデルに対する操作を管理する構造体
pub struct CommandManager {
    pub project: WeaverailProject,
    undo_stack: Vec<Box<dyn Command>>,
    redo_stack: Vec<Box<dyn Command>>,
    pub emitter: Box<dyn EventEmitter>,
}

impl CommandManager {
    pub fn new(emitter: Box<dyn EventEmitter>) -> Self {
        Self {
            emitter,
            project: WeaverailProject::default(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    /// 操作を実行する
    pub fn execute(&mut self, mut cmd: Box<dyn Command>) {
        if cmd
            .redo(&mut self.project, self.emitter.as_ref())
            .is_ok()
        {
            self.undo_stack.push(cmd);
            self.redo_stack.clear();
            self.bump_version();
        }
    }

    /// 元に戻す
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

    /// やり直す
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

    /// バージョンを進める
    fn bump_version(&mut self) {
        self.project.version = self.project.version.wrapping_add(1);
    }

    /// もとに戻すことが可能か
    pub fn undoable(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// やり直すことが可能か
    pub fn redoable(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}
