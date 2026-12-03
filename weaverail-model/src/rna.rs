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
