//! オブジェクト自身が自身の構造を説明するための型メタデータ。

/// フィールドの型メタデータ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FieldDna {
    pub id: &'static str,
    pub name: &'static str,
    pub type_name: &'static str,
    pub read_only: bool,
}

impl FieldDna {
    pub const fn new(id: &'static str, name: &'static str, type_name: &'static str) -> Self {
        Self {
            id,
            name,
            type_name,
            read_only: false,
        }
    }

    pub const fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }
}

/// 型のメタデータ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Dna {
    pub type_id: &'static str,
    pub type_name: &'static str,
    pub fields: &'static [FieldDna],
}

impl Dna {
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

    pub fn field(&self, id: &str) -> Option<&FieldDna> {
        self.fields.iter().find(|field| field.id == id)
    }
}

/// DNA を提供するオブジェクトが実装するトレイト。
pub trait DnaObject {
    fn dna() -> &'static Dna;
}

const PROJECT_FIELDS: &[FieldDna] = &[
    FieldDna::new("metadata", "metadata", "ProjectMetadata").read_only(),
    FieldDna::new("railway", "railway", "RailwayData"),
    FieldDna::new("views", "views", "Views"),
    FieldDna::new("id_issuer", "id_issuer", "IdIssuer").read_only(),
    FieldDna::new("version", "version", "u32").read_only(),
    FieldDna::new("properties", "properties", "ExtensionProperty"),
];
const PROJECT_DNA: Dna = Dna::new("WeaverailProject", "WeaverailProject", PROJECT_FIELDS);

impl DnaObject for crate::project::WeaverailProject {
    fn dna() -> &'static Dna {
        &PROJECT_DNA
    }
}

const RAILWAY_FIELDS: &[FieldDna] = &[
    FieldDna::new("stations", "stations", "IndexMap<StationId, Station>"),
    FieldDna::new("tracks", "tracks", "IndexMap<TrackId, Track>"),
    FieldDna::new("segments", "segments", "IndexMap<LineSegmentId, LineSegment>"),
    FieldDna::new("lines", "lines", "IndexMap<LineId, Line>"),
    FieldDna::new("train_types", "train_types", "IndexMap<TrainTypeId, TrainType>"),
    FieldDna::new(
        "template_trains",
        "template_trains",
        "IndexMap<TemplateTrainId, TemplateTrain>",
    ),
    FieldDna::new("timetables", "timetables", "IndexMap<TimetableId, Timetable>"),
    FieldDna::new("trains", "trains", "IndexMap<TrainId, Train>"),
];
const RAILWAY_DNA: Dna = Dna::new("RailwayData", "RailwayData", RAILWAY_FIELDS);

impl DnaObject for crate::railway_data::RailwayData {
    fn dna() -> &'static Dna {
        &RAILWAY_DNA
    }
}

const VIEWS_FIELDS: &[FieldDna] = &[FieldDna::new(
    "diagram_views",
    "diagram_views",
    "IndexMap<DiagramViewSettingsId, DiagramViewSettings>",
)];
const VIEWS_DNA: Dna = Dna::new("Views", "Views", VIEWS_FIELDS);

impl DnaObject for crate::views::Views {
    fn dna() -> &'static Dna {
        &VIEWS_DNA
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_dna_has_fields() {
        let dna = <crate::project::WeaverailProject as DnaObject>::dna();
        assert_eq!(dna.type_name, "WeaverailProject");
        assert!(dna.field("railway").is_some());
        assert!(dna.field("version").unwrap().read_only);
    }
}
