use serde::{Deserialize, Serialize};
use thiserror::Error;

/// モデル操作で発生するエラー
///
/// データの検索、追加、削除、検証、グラフ計算などで不変条件を満たせない場合に返す
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Error)]
pub enum ModelError {
    /// 対象のオブジェクトが見つからない
    #[error("object is not found.")]
    ObjectNotFound,
    /// 同じキーを持つオブジェクトが既に存在する
    #[error("key is duplicated.")]
    DuplicateKey,
    /// 他のオブジェクトから参照されているため操作できない
    #[error("external referenced.")]
    ExternalReferenced,
    /// 汎用的なモデルエラー
    ///
    /// 既存コードとの互換性のために残している
    /// 新しいコードでは、可能な限りより具体的な variant を使う
    #[error("external referenced.")]
    Error,
    /// 必要なデータが空
    #[error("empty")]
    Empty,
    /// ダイヤグラムグラフの構築または計算に失敗した
    #[error("diagram graph error.")]
    DiagramGraphError,
    /// ダイヤグラムグラフに閉路がある
    #[error("diagram graph found closed path.")]
    DiagramGraphClosedPath,
    /// オブジェクトの種類が期待と一致しない
    #[error("object kind is mismatched.")]
    ObjectKindMismatch,
}
