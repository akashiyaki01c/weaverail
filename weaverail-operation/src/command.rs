use weaverail_model::{error::ModelError, event::EmitEventType, project::WeaverailProject};

pub mod command_manager;
pub mod line;
pub mod script;
pub mod segment;
pub mod station;
pub mod template_train;
pub mod template_train_segment;
pub mod timetable;
pub mod track;
pub mod train;
pub mod train_order;
pub mod train_type;

/// フロントエンドなど外部へイベントを通知する
pub trait EventEmitter: Send + Sync {
    /// イベント種別と payload を通知する
    fn emit(&self, event: EmitEventType, payload: &str);
}

/// イベント通知を行わない `EventEmitter` 実装
pub struct EmptyEventEmitter;
impl EventEmitter for EmptyEventEmitter {
    fn emit(&self, _event: EmitEventType, _payload: &str) {
        // no-op
    }
}

/// `WeaverailProject` に対する取り消し可能な操作
pub trait Command: Send + Sync {
    /// 操作を適用する
    ///
    /// `execute` や Redo 時に呼ばれる
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError>;

    /// 操作を取り消す
    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError>;
}

/// コマンド実行時のエラー
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize, thiserror::Error)]
pub enum CommandError {
    /// モデル層で発生したエラー
    #[error(transparent)]
    ModelError(#[from] ModelError),
    /// 対象オブジェクトが見つからない
    #[error("target object is not found.")]
    TargetObjectNotFound,
    /// オブジェクトのキーが重複している
    #[error("key is duplicated.")]
    DuplicateKey,
    /// 対象オブジェクトが外部から参照されている
    #[error("external referenced.")]
    ExternalReference,
    /// 範囲外の要素を参照した
    #[error("index out of bounds.")]
    IndexOutOfBounds,
    /// データの整合性が取れていない
    #[error("data is inconsistent.")]
    Inconsistent,
    /// Mutex のロック取得に失敗した
    #[error("failed to lock mutex.")]
    MutexLockError,
    /// 操作に失敗した（メッセージ付き）
    #[error("{0}")]
    Message(String),
}

pub use command_manager::CommandManager;
pub use train_order::SetTrainOrderCommand;
