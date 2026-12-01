//! オブジェクト自身が自身の構造を説明するための型メタデータ

/// フィールドの型メタデータ
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FieldDna {
    /// フィールド識別子
    pub id: &'static str,
    /// 表示名
    pub name: &'static str,
    /// 型名
    pub type_name: &'static str,
    /// 読み取り専用か
    pub read_only: bool,
}

impl FieldDna {
    /// フィールドメタデータを作成する
    pub const fn new(id: &'static str, name: &'static str, type_name: &'static str) -> Self {
        Self {
            id,
            name,
            type_name,
            read_only: false,
        }
    }

    /// 読み取り専用フラグを立てる
    pub const fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }
}

/// 型のメタデータ
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Dna {
    /// 型識別子
    pub type_id: &'static str,
    /// 型名
    pub type_name: &'static str,
    /// フィールド一覧
    pub fields: &'static [FieldDna],
}

impl Dna {
    /// 型メタデータを作成する
    pub const fn new(
        type_id: &'static str,
        type_name: &'static str,
        fields: &'static [FieldDna],
    ) -> Self {
        Self {
            type_id,
            type_name,
            fields,
        }
    }

    /// フィールド ID からメタデータを取得する
    pub fn field(&self, id: &str) -> Option<&FieldDna> {
        self.fields.iter().find(|field| field.id == id)
    }
}

/// DNA を提供するオブジェクトが実装するトレイト
pub trait DnaObject {
    /// 型の DNA を返す
    fn dna() -> &'static Dna;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        DiagramViewSegment, DiagramViewSettings, DiagramViewSettingsId, ExtensionProperty, Line,
        LineId, LineSegment, LineSegmentId, SegmentRef, SegmentTrainOrder, SegmentTrainOrders,
        Station, StationId, StopType, TemplateSegment, TemplateTrain, TemplateTrainId,
        TemplateTrainSection, TemplateTrainSegment, TemplateTrainSegmentId, TemplateTrainStation,
        TemplateTrainStationId, Time, Timetable, TimetableId, Track, TrackId, Train, TrainId,
        TrainType, TrainTypeId,
    };

    #[test]
    fn project_dna_has_fields() {
        let dna = <crate::project::WeaverailProject as DnaObject>::dna();
        assert_eq!(dna.type_name, "WeaverailProject");
        assert!(dna.field("railway").is_some());
        assert!(dna.field("version").unwrap().read_only);
    }

    #[test]
    fn core_structs_have_dna() {
        let cases = [
            <crate::metadata::ProjectMetadata as DnaObject>::dna(),
            <crate::railway_data::RailwayData as DnaObject>::dna(),
            <crate::views::Views as DnaObject>::dna(),
            <crate::id_issuer::IdIssuer as DnaObject>::dna(),
            <ExtensionProperty as DnaObject>::dna(),
            <crate::identity::ObjectId as DnaObject>::dna(),
            <crate::identity::ObjectKind as DnaObject>::dna(),
            <crate::identity::ObjectReference as DnaObject>::dna(),
            <crate::model::id::WeaverailId as DnaObject>::dna(),
            <StationId as DnaObject>::dna(),
            <TrackId as DnaObject>::dna(),
            <LineSegmentId as DnaObject>::dna(),
            <LineId as DnaObject>::dna(),
            <TrainTypeId as DnaObject>::dna(),
            <TemplateTrainId as DnaObject>::dna(),
            <TemplateTrainSegmentId as DnaObject>::dna(),
            <TemplateTrainStationId as DnaObject>::dna(),
            <TimetableId as DnaObject>::dna(),
            <TrainId as DnaObject>::dna(),
            <DiagramViewSettingsId as DnaObject>::dna(),
            <Station as DnaObject>::dna(),
            <Track as DnaObject>::dna(),
            <LineSegment as DnaObject>::dna(),
            <SegmentRef as DnaObject>::dna(),
            <Line as DnaObject>::dna(),
            <TrainType as DnaObject>::dna(),
            <TemplateTrain as DnaObject>::dna(),
            <TemplateTrainSection as DnaObject>::dna(),
            <TemplateTrainSegment as DnaObject>::dna(),
            <TemplateTrainStation as DnaObject>::dna(),
            <StopType as DnaObject>::dna(),
            <Timetable as DnaObject>::dna(),
            <SegmentTrainOrders as DnaObject>::dna(),
            <Train as DnaObject>::dna(),
            <TemplateSegment as DnaObject>::dna(),
            <DiagramViewSettings as DnaObject>::dna(),
            <DiagramViewSegment as DnaObject>::dna(),
            <SegmentTrainOrder as DnaObject>::dna(),
            <Time as DnaObject>::dna(),
        ];

        for dna in cases {
            assert!(!dna.type_id.is_empty(), "{}", dna.type_name);
            assert!(!dna.type_name.is_empty(), "{}", dna.type_id);
        }
    }

    #[test]
    fn dna_print() {
        let cases = [
            <crate::metadata::ProjectMetadata as DnaObject>::dna(),
            <crate::railway_data::RailwayData as DnaObject>::dna(),
            <crate::views::Views as DnaObject>::dna(),
            <crate::id_issuer::IdIssuer as DnaObject>::dna(),
            <ExtensionProperty as DnaObject>::dna(),
            <crate::identity::ObjectId as DnaObject>::dna(),
            <crate::identity::ObjectKind as DnaObject>::dna(),
            <crate::identity::ObjectReference as DnaObject>::dna(),
            <crate::model::id::WeaverailId as DnaObject>::dna(),
            <StationId as DnaObject>::dna(),
            <TrackId as DnaObject>::dna(),
            <LineSegmentId as DnaObject>::dna(),
            <LineId as DnaObject>::dna(),
            <TrainTypeId as DnaObject>::dna(),
            <TemplateTrainId as DnaObject>::dna(),
            <TemplateTrainSegmentId as DnaObject>::dna(),
            <TemplateTrainStationId as DnaObject>::dna(),
            <TimetableId as DnaObject>::dna(),
            <TrainId as DnaObject>::dna(),
            <DiagramViewSettingsId as DnaObject>::dna(),
            <Station as DnaObject>::dna(),
            <Track as DnaObject>::dna(),
            <LineSegment as DnaObject>::dna(),
            <SegmentRef as DnaObject>::dna(),
            <Line as DnaObject>::dna(),
            <TrainType as DnaObject>::dna(),
            <TemplateTrain as DnaObject>::dna(),
            <TemplateTrainSection as DnaObject>::dna(),
            <TemplateTrainSegment as DnaObject>::dna(),
            <TemplateTrainStation as DnaObject>::dna(),
            <StopType as DnaObject>::dna(),
            <Timetable as DnaObject>::dna(),
            <SegmentTrainOrders as DnaObject>::dna(),
            <Train as DnaObject>::dna(),
            <TemplateSegment as DnaObject>::dna(),
            <DiagramViewSettings as DnaObject>::dna(),
            <DiagramViewSegment as DnaObject>::dna(),
            <SegmentTrainOrder as DnaObject>::dna(),
            <Time as DnaObject>::dna(),
        ];

        for dna in cases {
            println!("{:?}", dna);
        }
    }
}
