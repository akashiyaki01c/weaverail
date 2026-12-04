//! Weaverail上の識別子を表すデータ構造を定義するモジュールであり、以下のモデルの定義を内包する
//! - WeaverailId

use std::fmt::Display;

use serde::{Deserialize, Serialize};

/// Weaverail上の識別子を表す構造体
#[derive(
    weaverail_object::DnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Default,
    Eq,
    Hash,
    Copy,
    Serialize,
    Deserialize,
)]
#[ts(as = "String")]
#[dna(name = "value", type_name = "u32")]
pub struct WeaverailId(pub u32);
impl WeaverailId {
    /// 識別子を作成する。
    pub fn new(id: u32) -> Self {
        Self(id)
    }
}
impl Display for WeaverailId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::fmt::Debug for WeaverailId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_string())
    }
}

impl crate::model::RnaObject for WeaverailId {
    fn to_heddle(&self) -> Option<crate::path::Heddle> {
        Some(crate::path::Heddle::Id(*self))
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl TryFrom<crate::path::Heddle> for WeaverailId {
    type Error = crate::model::RnaError;

    fn try_from(value: crate::path::Heddle) -> Result<Self, Self::Error> {
        if let crate::path::Heddle::Id(id) = value {
            Ok(id)
        } else {
            Err(crate::model::RnaError::TypeMismatch)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        error::ModelError,
        identity::{ObjectId, ObjectKind},
        model::RnaObject,
        path::Heddle,
    };

    #[test]
    fn weaverail_id_display_and_debug() {
        let id = WeaverailId::new(42);
        assert_eq!(id.to_string(), "42");
        assert_eq!(format!("{id:?}"), "42");
    }

    #[test]
    fn weaverail_id_heddle_conversion() {
        let id = WeaverailId::new(7);
        let heddle = id.to_heddle().unwrap();
        assert_eq!(heddle, Heddle::Id(id));
        assert_eq!(WeaverailId::try_from(heddle), Ok(id));
        assert_eq!(
            WeaverailId::try_from(Heddle::U32(7)),
            Err(crate::model::RnaError::TypeMismatch)
        );
    }

    #[test]
    fn generated_id_display_and_debug_use_prefix() {
        let id = crate::model::StationId::new(WeaverailId::new(12));
        assert_eq!(id.to_string(), "STA_12");
        assert_eq!(format!("{id:?}"), "STA_12");
    }

    #[test]
    fn generated_id_serde_roundtrip() {
        let id = crate::model::StationId::new(WeaverailId::new(12));
        let encoded = ron::to_string(&id).unwrap();
        let decoded: crate::model::StationId = ron::from_str(&encoded).unwrap();
        assert_eq!(decoded, id);
    }

    #[test]
    fn generated_id_deserialize_rejects_invalid_strings() {
        for value in ["STA", "TRC_1", "STA_abc", "STA_"] {
            assert!(
                ron::from_str::<crate::model::StationId>(&format!("\"{value}\"")).is_err(),
                "value = {value}"
            );
        }
    }

    #[test]
    fn generated_id_object_id_conversion() {
        let id = crate::model::StationId::new(WeaverailId::new(3));
        let object_id = ObjectId::from(id);
        assert_eq!(object_id, ObjectId::new(ObjectKind::Station, 3));
        assert_eq!(crate::model::StationId::try_from(object_id), Ok(id));

        let wrong_kind = ObjectId::new(ObjectKind::Track, 3);
        assert_eq!(
            crate::model::StationId::try_from(wrong_kind),
            Err(ModelError::ObjectKindMismatch)
        );
    }

    #[test]
    fn generated_id_heddle_conversion() {
        let id = crate::model::StationId::new(WeaverailId::new(5));
        assert_eq!(id.to_heddle(), Some(Heddle::Id(WeaverailId::new(5))));
        assert_eq!(
            crate::model::StationId::try_from(Heddle::Id(WeaverailId::new(5))),
            Ok(id)
        );
        assert_eq!(
            crate::model::StationId::try_from(Heddle::Null),
            Err(crate::model::RnaError::TypeMismatch)
        );
    }
}

#[macro_export]
macro_rules! weaverail_id {
    ($name: ident, $id: expr, $kind: ident) => {
        #[derive(ts_rs::TS, Clone, Copy, PartialEq, Eq, Hash, Default)]
        pub struct $name(pub $crate::model::id::WeaverailId);

        impl $name {
            pub fn new(id: $crate::model::id::WeaverailId) -> Self {
                Self(id)
            }
            pub fn to_string(&self) -> String {
                format!("{}{}", $id, self.0.to_string())
            }
        }
        impl Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                serializer.serialize_str(&self.to_string())
            }
        }
        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                use std::str::FromStr;

                let s = String::deserialize(deserializer)?;
                let id = s.get(..4).ok_or_else(|| {
                    serde::de::Error::custom("id string is shorter than the prefix")
                })?;
                let uuid = s.get(4..).ok_or_else(|| {
                    serde::de::Error::custom("id string is shorter than the prefix")
                })?;

                let number = u32::from_str(uuid);
                if let Ok(number) = number {
                    if id != $id {
                        return Err(serde::de::Error::custom("type is invalid"));
                    }
                    Ok(Self($crate::model::id::WeaverailId(number)))
                } else {
                    return Err(serde::de::Error::custom("type is invalid"));
                }
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.to_string())
            }
        }
        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.to_string())
            }
        }

        impl $crate::model::RnaObject for $name {
            fn to_heddle(&self) -> Option<$crate::path::Heddle> {
                self.0.to_heddle()
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
        }

        impl TryFrom<$crate::path::Heddle> for $name {
            type Error = $crate::model::RnaError;

            fn try_from(value: $crate::path::Heddle) -> Result<Self, Self::Error> {
                if let $crate::path::Heddle::Id(id) = value {
                    Ok($name(id))
                } else {
                    Err($crate::model::RnaError::TypeMismatch)
                }
            }
        }

        impl From<$name> for $crate::identity::ObjectId {
            fn from(value: $name) -> Self {
                $crate::identity::ObjectId::new(
                    $crate::identity::ObjectKind::$kind,
                    value.0.0,
                )
            }
        }

        impl TryFrom<$crate::identity::ObjectId> for $name {
            type Error = $crate::error::ModelError;

            fn try_from(value: $crate::identity::ObjectId) -> Result<Self, Self::Error> {
                if value.kind != $crate::identity::ObjectKind::$kind {
                    return Err($crate::error::ModelError::ObjectKindMismatch);
                }
                Ok($name($crate::model::id::WeaverailId(value.value)))
            }
        }

        impl $crate::primitives::TotalSizable<$name> for $name {
            fn get_heap_memory_size(&self) -> usize {
                0
            }
        }

        impl $crate::dna::DnaObject for $name {
            fn dna() -> &'static $crate::dna::Dna {
                const FIELDS: &[$crate::dna::FieldDna] = &[$crate::dna::FieldDna::new(
                    "0",
                    "value",
                    "WeaverailId",
                )];
                const DNA: $crate::dna::Dna =
                    $crate::dna::Dna::new(stringify!($name), stringify!($name), FIELDS);
                &DNA
            }
        }
    };
}
