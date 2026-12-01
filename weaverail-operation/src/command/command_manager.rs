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
}

impl CommandManager {
    /// 空のプロジェクトと履歴を持つ `CommandManager` を作成する
    pub fn new(emitter: Box<dyn EventEmitter>) -> Self {
        Self {
            emitter,
            project: WeaverailProject::default(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    /// コマンドを実行する
    ///
    /// `redo` が成功した場合、Undo スタックへ積み Redo スタックを消去する
    /// 失敗したコマンドは履歴に積まない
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

    /// Undo 可能かを返す
    pub fn undoable(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Redo 可能かを返す
    pub fn redoable(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}
