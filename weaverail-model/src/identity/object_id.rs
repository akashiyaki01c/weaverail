//! 型に依存しない共通のオブジェクト識別子。

use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// WeaverailProject 内で識別されるオブジェクトの種類。
#[derive(
    weaverail_object::DnaObjectable,
    ts_rs::TS,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Debug,
    Serialize,
    Deserialize,
)]
pub enum ObjectKind {
    Station,
    Track,
    Segment,
    Line,
    TrainType,
    TemplateTrain,
    TemplateTrainSegment,
    TemplateTrainStation,
    Timetable,
    Train,
    DiagramViewSettings,
}

/// 型に依存しない共通のオブジェクト識別子。
#[derive(
    weaverail_object::DnaObjectable,
    ts_rs::TS,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Debug,
    Serialize,
    Deserialize,
)]
pub struct ObjectId {
    pub kind: ObjectKind,
    pub value: u32,
}

impl ObjectId {
    /// オブジェクト識別子を作成する。
    pub fn new(kind: ObjectKind, value: u32) -> Self {
        Self { kind, value }
    }

    /// 識別子の接頭辞を返す（例: `STA`）。
    pub fn prefix(&self) -> &'static str {
        match self.kind {
            ObjectKind::Station => "STA",
            ObjectKind::Track => "TRC",
            ObjectKind::Segment => "SGM",
            ObjectKind::Line => "LIN",
            ObjectKind::TrainType => "TYP",
            ObjectKind::TemplateTrain => "TTR",
            ObjectKind::TemplateTrainSegment => "TSG",
            ObjectKind::TemplateTrainStation => "TST",
            ObjectKind::Timetable => "TBL",
            ObjectKind::Train => "TRA",
            ObjectKind::DiagramViewSettings => "DVS",
        }
    }
}

impl std::fmt::Display for ObjectId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}_{}", self.prefix(), self.value)
    }
}

impl FromStr for ObjectId {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (prefix, value) = input
            .split_once('_')
            .ok_or_else(|| format!("invalid object id: {input}"))?;
        let value = value
            .parse::<u32>()
            .map_err(|_| format!("invalid object id: {input}"))?;
        let kind = match prefix {
            "STA" => ObjectKind::Station,
            "TRC" => ObjectKind::Track,
            "SGM" => ObjectKind::Segment,
            "LIN" => ObjectKind::Line,
            "TYP" => ObjectKind::TrainType,
            "TTR" => ObjectKind::TemplateTrain,
            "TSG" => ObjectKind::TemplateTrainSegment,
            "TST" => ObjectKind::TemplateTrainStation,
            "TBL" => ObjectKind::Timetable,
            "TRA" => ObjectKind::Train,
            "DVS" => ObjectKind::DiagramViewSettings,
            _ => return Err(format!("unknown object id prefix: {prefix}")),
        };
        Ok(Self::new(kind, value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_kinds() -> [(ObjectKind, &'static str); 11] {
        [
            (ObjectKind::Station, "STA"),
            (ObjectKind::Track, "TRC"),
            (ObjectKind::Segment, "SGM"),
            (ObjectKind::Line, "LIN"),
            (ObjectKind::TrainType, "TYP"),
            (ObjectKind::TemplateTrain, "TTR"),
            (ObjectKind::TemplateTrainSegment, "TSG"),
            (ObjectKind::TemplateTrainStation, "TST"),
            (ObjectKind::Timetable, "TBL"),
            (ObjectKind::Train, "TRA"),
            (ObjectKind::DiagramViewSettings, "DVS"),
        ]
    }

    #[test]
    fn object_id_equality() {
        let a = ObjectId::new(ObjectKind::Station, 1);
        let b = ObjectId::new(ObjectKind::Station, 1);
        let c = ObjectId::new(ObjectKind::Track, 1);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn prefixes_and_display() {
        for (kind, prefix) in all_kinds() {
            let id = ObjectId::new(kind, 42);
            assert_eq!(id.prefix(), prefix);
            assert_eq!(id.to_string(), format!("{prefix}_42"));
        }
    }

    #[test]
    fn from_str_roundtrips_every_kind() {
        for (kind, prefix) in all_kinds() {
            let id = ObjectId::new(kind, 7);
            let text = format!("{prefix}_7");
            assert_eq!(text.parse::<ObjectId>().unwrap(), id);
            assert_eq!(id.to_string(), text);
        }
    }

    #[test]
    fn from_str_rejects_invalid_input() {
        assert!("STA42".parse::<ObjectId>().is_err());
        assert!("STA_".parse::<ObjectId>().is_err());
        assert!("STA_abc".parse::<ObjectId>().is_err());
        assert!("XXX_1".parse::<ObjectId>().is_err());
    }

    #[test]
    fn serde_roundtrip() {
        let id = ObjectId::new(ObjectKind::TemplateTrainStation, 123);
        let encoded = ron::to_string(&id).unwrap();
        let decoded: ObjectId = ron::from_str(&encoded).unwrap();
        assert_eq!(decoded, id);
    }
}
