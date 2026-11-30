//! プロジェクト全体を管理する最上位の単位。

use serde::{Deserialize, Serialize};

use crate::{
    error::ModelError,
    id_issuer::IdIssuer,
    identity::ObjectReference,
    metadata::ProjectMetadata,
    model::{DiagramViewSettingsId, ExtensionProperty},
    primitives::propatiable::PropertiableObject,
    railway_data::RailwayData,
    views::Views,
};

/// Weaverail プロジェクト全体を表す唯一の正規データ構造。
#[derive(
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Default,
    Serialize,
    Deserialize,
)]
pub struct WeaverailProject {
    /// プロジェクトに関する基本情報
    pub metadata: ProjectMetadata,
    /// 鉄道・運行に関するドメインデータ
    pub railway: RailwayData,
    /// 表示・編集のためのビュー定義
    pub views: Views,
    /// プロジェクト内で一意なIDの発行状態
    pub id_issuer: IdIssuer,
    /// 変更バージョン
    pub version: u32,
    /// プロジェクトの拡張プロパティ
    pub properties: ExtensionProperty,
}

impl WeaverailProject {
    /// プロジェクト全体の不変条件を検証する。
    pub fn validate(&self) -> Result<(), ModelError> {
        self.railway.validate()?;
        self.views.validate(&self.railway)?;
        Ok(())
    }

    /// ダイヤグラムビューの検証を RailwayData と合わせて行う。
    pub fn validate_diagram_view_settings(
        &self,
        id: DiagramViewSettingsId,
    ) -> Result<(), ModelError> {
        self.views.validate_diagram_view_settings(&self.railway, id)
    }

    /// 指定されたオブジェクトを参照している参照を列挙する。
    pub fn references_to(
        &self,
        target: crate::identity::ObjectId,
    ) -> Vec<ObjectReference> {
        let mut found = self.railway.references_to(target);
        found.extend(self.views.references_to(target));
        found
    }

    /// 指定されたオブジェクトが参照されているかを確認する。
    pub fn is_referenced(&self, target: crate::identity::ObjectId) -> bool {
        !self.references_to(target).is_empty()
    }
}

impl PropertiableObject for WeaverailProject {
    fn get_property(&self, id: &str) -> Option<&crate::path::Heddle> {
        self.properties.get(id)
    }

    fn set_property(
        &mut self,
        id: &str,
        value: crate::path::Heddle,
    ) -> Option<crate::path::Heddle> {
        self.properties.set(id, value)
    }

    fn remove_property(&mut self, id: &str) -> Option<crate::path::Heddle> {
        self.properties.remove(id)
    }
}

