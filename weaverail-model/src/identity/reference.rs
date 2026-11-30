//! オブジェクト間の参照情報を表す型。

use super::object_id::ObjectId;

/// 参照元・参照先・参照フィールドを表す。
#[derive(ts_rs::TS, Clone, PartialEq, Eq, Hash, Debug)]
pub struct ObjectReference {
    pub source: ObjectId,
    pub target: ObjectId,
    pub field: &'static str,
}

impl ObjectReference {
    pub fn new(source: ObjectId, target: ObjectId, field: &'static str) -> Self {
        Self {
            source,
            target,
            field,
        }
    }
}
