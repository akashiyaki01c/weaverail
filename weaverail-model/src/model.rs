//! Weaverail のドメインエンティティを定義するモジュール。

pub mod diagram_view_settings;
pub mod headway;
pub mod id;
pub mod line;
pub mod line_segment;
pub mod segment_train_order;
pub mod station;
pub mod template_train;
pub mod time;
pub mod timetable;
pub mod track;
pub mod train;
pub mod train_type;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::path::Heddle;

pub use diagram_view_settings::*;
pub use headway::*;
pub use line::*;
pub use line_segment::*;
pub use segment_train_order::*;
pub use station::*;
pub use template_train::*;
pub use time::Time;
pub use timetable::*;
pub use track::*;
pub use train::*;
pub use train_type::*;

pub use crate::project::WeaverailProject;
pub use crate::primitives::propatiable::PropertiableObject;
pub use crate::railway_data::RailwayData;
pub use crate::views::Views;


// weaverail-object derive が crate::model 配下を参照するため再公開する。
pub use crate::rna::{RnaError, RnaObject};

/// ユーザ定義で拡張が行える拡張プロパティを表す構造体
#[derive(
    weaverail_object::DnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Default,
    Serialize,
    Deserialize,
    weaverail_object::RnaObjectable,
)]
#[dna(name = "values", type_name = "IndexMap<String,Heddle>")]
pub struct ExtensionProperty(IndexMap<String, Heddle>);

impl ExtensionProperty {
    /// 空の拡張プロパティ集合を作成する
    pub fn new() -> Self {
        Self(IndexMap::new())
    }

    /// 値を取得する
    pub fn get(&self, id: &str) -> Option<&Heddle> {
        self.0.get(id)
    }

    /// 値を設定する
    pub fn set(&mut self, id: &str, value: Heddle) -> Option<Heddle> {
        self.0.insert(id.to_string(), value)
    }

    /// 値を削除する
    pub fn remove(&mut self, id: &str) -> Option<Heddle> {
        self.0.shift_remove(id)
    }

    /// `PropertyKey` で値を取得する
    pub fn get_by_key(&self, key: &crate::primitives::propatiable::PropertyKey) -> Option<&Heddle> {
        self.get(&key.to_string())
    }

    /// `PropertyKey` で値を設定する
    pub fn set_by_key(
        &mut self,
        key: &crate::primitives::propatiable::PropertyKey,
        value: Heddle,
    ) -> Option<Heddle> {
        self.set(&key.to_string(), value)
    }

    /// `PropertyKey` で値を削除する
    pub fn remove_by_key(
        &mut self,
        key: &crate::primitives::propatiable::PropertyKey,
    ) -> Option<Heddle> {
        self.remove(&key.to_string())
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        identity::{ObjectId, ObjectKind, ObjectReference},
        project::WeaverailProject,
        railway_data::RailwayData,
        result_weft::ResultWeftTrain,
        views::Views,
    };
    use ts_rs::{Config, TS};

    #[test]
    fn export_types() {
        let cfg = Config::new();
        WeaverailProject::export_all(&cfg).expect("TS export failed");
        RailwayData::export_all(&cfg).expect("TS export failed");
        Views::export_all(&cfg).expect("TS export failed");
        ResultWeftTrain::export_all(&cfg).expect("TS export failed");
        ObjectId::export_all(&cfg).expect("TS export failed");
        ObjectKind::export_all(&cfg).expect("TS export failed");
        ObjectReference::export_all(&cfg).expect("TS export failed");
    }
}
