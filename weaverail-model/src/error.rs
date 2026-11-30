use serde::{Deserialize, Serialize};
use thiserror::Error;

/// モデル操作上のエラーを表す
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Error)]
pub enum ModelError {
    #[error("object is not found.")]
    ObjectNotFound,
    #[error("key is duplicated.")]
    DuplicateKey,
    #[error("external referenced.")]
    ExternalReferenced,
    #[error("external referenced.")]
    Error,
    #[error("empty")]
    Empty,
    #[error("diagram graph error.")]
    DiagramGraphError,
    #[error("diagram graph found closed path.")]
    DiagramGraphClosedPath,
    #[error("object kind is mismatched.")]
    ObjectKindMismatch,
}
