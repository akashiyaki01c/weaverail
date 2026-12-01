use std::{fmt, str::FromStr};

use crate::path::Heddle;

/// 名前空間付きの拡張プロパティキー
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct PropertyKey {
    /// キーの名前空間
    pub namespace: String,
    /// 名前空間内の名前
    pub name: String,
}

impl PropertyKey {
    /// 名前空間と名前からキーを作成する
    pub fn new(namespace: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            namespace: namespace.into(),
            name: name.into(),
        }
    }

    /// `namespace.name` 形式の文字列を解析する
    ///
    /// 最初の `.` を境に分割する
    /// `.` がない場合は名前空間を `default` とみなす
    pub fn parse_key(value: &str) -> Self {
        match value.split_once('.') {
            Some((namespace, name)) if !namespace.is_empty() && !name.is_empty() => {
                Self::new(namespace, name)
            }
            _ => Self::new("default", value),
        }
    }
}

impl fmt::Display for PropertyKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.namespace, self.name)
    }
}

impl FromStr for PropertyKey {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::parse_key(s))
    }
}

impl From<&str> for PropertyKey {
    fn from(value: &str) -> Self {
        Self::parse_key(value)
    }
}

/// 拡張プロパティを保持する構造体を表すトレイト
pub trait PropertiableObject {
    /// 拡張プロパティの値を取得する
    fn get_property(&self, id: &str) -> Option<&Heddle>;
    /// 拡張プロパティの値を設定する
    fn set_property(&mut self, id: &str, value: Heddle) -> Option<Heddle>;
    /// 拡張プロパティの値を削除する
    fn remove_property(&mut self, id: &str) -> Option<Heddle>;
}
