use std::cell::Cell;

use serde::{Deserialize, Serialize};

use crate::model::id::WeaverailId;

/// プロジェクト内で一意な [`WeaverailId`] を発行する
///
/// `next` は現在値を返してから内部カウンタを進める
/// 発行済み ID の永続化や衝突検出は、呼び出し側またはプロジェクト全体の整合性管理が担う
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Default,
    Serialize,
    Deserialize,
)]
pub struct IdIssuer {
    #[dna(read_only)]
    current: Cell<u32>,
}

impl IdIssuer {
    /// カウンタが 0 の `IdIssuer` を作成する
    pub fn new() -> Self {
        Self {
            current: Cell::new(0),
        }
    }

    /// 次の ID を発行する
    ///
    /// 同じ `IdIssuer` に対して呼び出すたびに、返る ID の内部値は 1 ずつ増える
    pub fn next(&self) -> WeaverailId {
        let value = self.current.get();
        let result = WeaverailId(value);
        self.current.set(value + 1);
        result
    }
}
