//! オブジェクトの識別・参照を扱うモジュール。

pub mod object_id;
pub mod reference;

pub use object_id::{ObjectId, ObjectKind};
pub use reference::ObjectReference;
