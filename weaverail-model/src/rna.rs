//! オブジェクトに対する動的なアクセス機構。

use std::{any::Any, cell::Cell, hash::Hash};

use indexmap::IndexMap;

use crate::{model::Time, path::Heddle};

/// 動的アクセスのためのエラー型
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum RnaError {
    #[error("フィールド '{0}' が見つかりません")]
    FieldNotFound(String),

    #[error("型の不一致: 値をこのフィールドの型に変換できませんでした")]
    TypeMismatch,

    #[error("このフィールドは読み取り専用です")]
    ReadOnly,
}

/// 全ての DNA 構造体・基本型が実装する「動的アクセス窓口」トレイト
pub trait RnaObject: Any {
    /// フィールドの参照を取得する
    fn rna_get(&self, _key: &str) -> Option<&dyn RnaObject> {
        None
    }

    /// フィールドの可変参照を取得する
    fn rna_get_mut(&mut self, _key: &str) -> Option<&mut dyn RnaObject> {
        None
    }

    /// Heddle を使って直接値を書き換える
    fn rna_set(&mut self, key: &str, _value: Heddle) -> Result<(), RnaError> {
        Err(RnaError::FieldNotFound(key.to_string()))
    }

    /// 自身を Heddle に変換して取り出す
    fn to_heddle(&self) -> Option<Heddle> {
        None
    }

    /// Downcast 用の Any 参照取得
    fn as_any(&self) -> &dyn Any;
}

macro_rules! impl_rna_obj {
    ($t:ty, $e:ident) => {
        impl RnaObject for $t {
            fn to_heddle(&self) -> Option<Heddle> {
                Some(Heddle::$e(*self))
            }
            fn as_any(&self) -> &dyn Any {
                self
            }
        }
        impl TryFrom<Heddle> for $t {
            type Error = crate::rna::RnaError;

            fn try_from(value: Heddle) -> Result<Self, Self::Error> {
                match value {
                    Heddle::$e(s) => Ok(s),
                    _ => Err(crate::rna::RnaError::TypeMismatch),
                }
            }
        }
    };
}
impl_rna_obj!(bool, Boolean);
impl_rna_obj!(u8, U8);
impl_rna_obj!(i8, I8);
impl_rna_obj!(u16, U16);
impl_rna_obj!(i16, I16);
impl_rna_obj!(u32, U32);
impl_rna_obj!(i32, I32);
impl_rna_obj!(u64, U64);
impl_rna_obj!(i64, I64);
impl_rna_obj!(u128, U128);
impl_rna_obj!(i128, I128);
impl_rna_obj!(f32, F32);
impl_rna_obj!(f64, F64);

impl<T: RnaObject> RnaObject for Option<T> {
    fn to_heddle(&self) -> Option<Heddle> {
        match self {
            Some(value) => value.to_heddle(),
            None => Some(Heddle::Null),
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl<T> TryFrom<Heddle> for Option<T>
where
    T: TryFrom<Heddle, Error = RnaError>,
{
    type Error = RnaError;

    fn try_from(value: Heddle) -> Result<Self, Self::Error> {
        match value {
            Heddle::Null => Ok(None),
            value => Ok(Some(T::try_from(value)?)),
        }
    }
}

impl<T: RnaObject + Copy> RnaObject for Cell<T> {
    fn to_heddle(&self) -> Option<Heddle> {
        self.get().to_heddle()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl<T: RnaObject + Copy + TryFrom<Heddle>> TryFrom<Heddle> for Cell<T> {
    type Error = crate::rna::RnaError;

    fn try_from(value: Heddle) -> Result<Self, Self::Error> {
        Ok(Cell::new(
            T::try_from(value).map_err(|_| RnaError::TypeMismatch)?,
        ))
    }
}
impl RnaObject for String {
    fn to_heddle(&self) -> Option<Heddle> {
        Some(Heddle::String(self.clone()))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl TryFrom<Heddle> for String {
    type Error = crate::rna::RnaError;

    fn try_from(value: Heddle) -> Result<Self, Self::Error> {
        match value {
            Heddle::String(s) => Ok(s),
            _ => Err(crate::rna::RnaError::TypeMismatch),
        }
    }
}
impl RnaObject for Vec<Heddle> {
    fn to_heddle(&self) -> Option<Heddle> {
        Some(Heddle::Array(self.clone()))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl TryFrom<Heddle> for Vec<Heddle> {
    type Error = crate::rna::RnaError;

    fn try_from(value: Heddle) -> Result<Self, Self::Error> {
        match value {
            Heddle::Array(s) => Ok(s),
            _ => Err(crate::rna::RnaError::TypeMismatch),
        }
    }
}
impl<T: RnaObject> RnaObject for Vec<T> {
    fn to_heddle(&self) -> Option<Heddle> {
        let value: Vec<_> = self.iter().map(|v| v.to_heddle()).collect();
        if value.iter().all(|v| v.is_some()) {
            Some(Heddle::Array(
                value.into_iter().map(|v| v.unwrap()).collect(),
            ))
        } else {
            None
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl<T> TryFrom<Heddle> for Vec<T>
where
    T: TryFrom<Heddle, Error = crate::rna::RnaError>,
{
    type Error = crate::rna::RnaError;

    fn try_from(value: Heddle) -> Result<Self, Self::Error> {
        match value {
            Heddle::Array(s) => s.into_iter().map(T::try_from).collect(),
            _ => Err(crate::rna::RnaError::TypeMismatch),
        }
    }
}
impl RnaObject for IndexMap<String, Heddle> {
    fn to_heddle(&self) -> Option<Heddle> {
        let mut map = IndexMap::new();
        for (key, value) in self {
            map.insert(Heddle::String(key.clone()), value.clone());
        }
        Some(Heddle::Compound(map))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl TryFrom<Heddle> for IndexMap<String, Heddle> {
    type Error = crate::rna::RnaError;

    fn try_from(value: Heddle) -> Result<Self, Self::Error> {
        match value {
            Heddle::Compound(s) => {
                let mut map = IndexMap::new();
                for (key, value) in &s {
                    map.insert(String::try_from(key.clone())?, value.clone());
                }
                Ok(map)
            }
            _ => Err(crate::rna::RnaError::TypeMismatch),
        }
    }
}
impl RnaObject for IndexMap<Heddle, Heddle> {
    fn to_heddle(&self) -> Option<Heddle> {
        Some(Heddle::Compound(self.clone()))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl TryFrom<Heddle> for IndexMap<Heddle, Heddle> {
    type Error = crate::rna::RnaError;

    fn try_from(value: Heddle) -> Result<Self, Self::Error> {
        match value {
            Heddle::Compound(s) => Ok(s),
            _ => Err(crate::rna::RnaError::TypeMismatch),
        }
    }
}
impl<T: RnaObject + Hash, S: RnaObject> RnaObject for IndexMap<T, S> {
    fn to_heddle(&self) -> Option<Heddle> {
        let mut map = IndexMap::new();
        for (key, value) in self {
            map.insert(key.to_heddle()?, value.to_heddle()?);
        }
        Some(Heddle::Compound(map))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl<T, S> TryFrom<Heddle> for IndexMap<T, S>
where
    T: RnaObject + Hash + TryFrom<Heddle, Error = RnaError> + Eq,
    S: RnaObject + TryFrom<Heddle, Error = RnaError>,
{
    type Error = crate::rna::RnaError;

    fn try_from(value: Heddle) -> Result<Self, Self::Error> {
        match value {
            Heddle::Compound(s) => {
                let mut map = IndexMap::new();
                for (key, value) in &s {
                    map.insert(T::try_from(key.clone())?, S::try_from(value.clone())?);
                }
                Ok(map)
            }
            _ => Err(crate::rna::RnaError::TypeMismatch),
        }
    }
}
impl RnaObject for Time {
    fn to_heddle(&self) -> Option<Heddle> {
        Some(Heddle::Time(*self))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
impl TryFrom<Heddle> for Time {
    type Error = crate::rna::RnaError;

    fn try_from(value: Heddle) -> Result<Self, Self::Error> {
        match value {
            Heddle::Time(s) => Ok(s),
            _ => Err(crate::rna::RnaError::TypeMismatch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{id::WeaverailId, time::Time};
    use std::any::Any;

    #[derive(Default)]
    struct Empty;

    impl RnaObject for Empty {
        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    struct NoHeddle;

    impl RnaObject for NoHeddle {
        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    #[test]
    fn primitive_roundtrips() {
        macro_rules! check {
            ($ty:ty, $variant:ident, $value:expr) => {{
                let value: $ty = $value;
                let heddle = value.to_heddle().unwrap();
                assert_eq!(heddle, Heddle::$variant(value));
                assert_eq!(<$ty>::try_from(heddle).unwrap(), value);
            }};
        }

        check!(bool, Boolean, true);
        check!(u8, U8, 1);
        check!(i8, I8, -2);
        check!(u16, U16, 3);
        check!(i16, I16, -4);
        check!(u32, U32, 5);
        check!(i32, I32, -6);
        check!(u64, U64, 7);
        check!(i64, I64, -8);
        check!(u128, U128, 9);
        check!(i128, I128, -10);
        check!(f32, F32, 1.25);
        check!(f64, F64, -2.5);
    }

    #[test]
    fn string_array_and_compound_roundtrip() {
        let text = String::from("hello");
        assert_eq!(text.to_heddle(), Some(Heddle::String(text.clone())));
        assert_eq!(String::try_from(Heddle::String(text.clone())), Ok(text));

        let array = vec![Heddle::U8(1), Heddle::String(String::from("x"))];
        assert_eq!(array.to_heddle(), Some(Heddle::Array(array.clone())));
        assert_eq!(
            Vec::<Heddle>::try_from(Heddle::Array(array.clone())),
            Ok(array)
        );

        let mut compound = IndexMap::new();
        compound.insert(Heddle::String(String::from("key")), Heddle::U8(1));
        assert_eq!(
            compound.to_heddle(),
            Some(Heddle::Compound(compound.clone()))
        );
        assert_eq!(
            IndexMap::<Heddle, Heddle>::try_from(Heddle::Compound(compound.clone())),
            Ok(compound)
        );
    }

    #[test]
    fn option_and_cell_roundtrip() {
        assert_eq!(Some(3u8).to_heddle(), Some(Heddle::U8(3)));
        assert_eq!(None::<u8>.to_heddle(), Some(Heddle::Null));

        assert_eq!(Option::<u8>::try_from(Heddle::Null), Ok(None));
        assert_eq!(Option::<u8>::try_from(Heddle::U8(3)), Ok(Some(3)));
        assert_eq!(
            Option::<u8>::try_from(Heddle::U32(3)),
            Err(RnaError::TypeMismatch)
        );

        let cell = Cell::new(5u8);
        assert_eq!(cell.to_heddle(), Some(Heddle::U8(5)));
        let converted = Cell::<u8>::try_from(Heddle::U8(5)).unwrap();
        assert_eq!(converted.get(), 5);
        assert_eq!(
            Cell::<u8>::try_from(Heddle::U32(5)).err(),
            Some(RnaError::TypeMismatch)
        );
    }

    #[test]
    fn generic_vec_and_indexmap_roundtrip() {
        let values = vec![1u32, 2, 3];
        let heddle = values.to_heddle().unwrap();
        assert_eq!(
            heddle,
            Heddle::Array(vec![Heddle::U32(1), Heddle::U32(2), Heddle::U32(3)])
        );
        assert_eq!(Vec::<u32>::try_from(heddle), Ok(values));

        let mut map = IndexMap::new();
        map.insert(String::from("one"), String::from("1"));
        let heddle = map.to_heddle().unwrap();
        assert_eq!(IndexMap::<String, String>::try_from(heddle), Ok(map));
    }

    #[test]
    fn vec_returns_none_when_any_element_is_not_representable() {
        let values = vec![NoHeddle, NoHeddle];
        assert_eq!(values.to_heddle(), None);
    }

    #[test]
    fn time_roundtrip() {
        let time = Time::new(1, 2, 3);
        assert_eq!(time.to_heddle(), Some(Heddle::Time(time)));
        assert_eq!(Time::try_from(Heddle::Time(time)), Ok(time));
        assert_eq!(Time::try_from(Heddle::U32(1)), Err(RnaError::TypeMismatch));
    }

    #[test]
    fn default_implementations_report_missing_fields() {
        let mut value = Empty;
        assert!(value.rna_get("field").is_none());
        assert!(value.rna_get_mut("field").is_none());
        assert_eq!(
            value.rna_set("field", Heddle::Null),
            Err(RnaError::FieldNotFound("field".to_string()))
        );
        assert!(value.to_heddle().is_none());
    }

    #[test]
    fn conversion_errors_are_type_mismatch() {
        assert_eq!(
            u8::try_from(Heddle::U16(1)).err(),
            Some(RnaError::TypeMismatch)
        );
        assert_eq!(
            String::try_from(Heddle::U8(1)).err(),
            Some(RnaError::TypeMismatch)
        );
        assert_eq!(
            Vec::<u32>::try_from(Heddle::U8(1)).err(),
            Some(RnaError::TypeMismatch)
        );
        assert_eq!(
            IndexMap::<String, Heddle>::try_from(Heddle::U8(1)).err(),
            Some(RnaError::TypeMismatch)
        );
    }

    #[test]
    fn error_display_contains_context() {
        assert!(
            RnaError::FieldNotFound("name".to_string())
                .to_string()
                .contains("name")
        );
        assert!(!RnaError::TypeMismatch.to_string().is_empty());
        assert!(!RnaError::ReadOnly.to_string().is_empty());
    }

    #[test]
    fn weaverail_id_uses_id_heddle() {
        let id = WeaverailId::new(4);
        assert_eq!(id.to_heddle(), Some(Heddle::Id(id)));
        assert_eq!(WeaverailId::try_from(Heddle::Id(id)), Ok(id));
    }
}
