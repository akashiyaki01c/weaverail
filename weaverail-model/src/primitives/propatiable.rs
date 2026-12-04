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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ExtensionProperty;

    #[test]
    fn parse_key_splits_on_first_dot() {
        let key = PropertyKey::parse_key("display.zoom");
        assert_eq!(key.namespace, "display");
        assert_eq!(key.name, "zoom");

        let key = PropertyKey::parse_key("a.b.c");
        assert_eq!(key.namespace, "a");
        assert_eq!(key.name, "b.c");
    }

    #[test]
    fn parse_key_falls_back_to_default_namespace() {
        for value in ["zoom", ".zoom", "display.", "."] {
            let key = PropertyKey::parse_key(value);
            assert_eq!(key.namespace, "default", "value = {value}");
            assert_eq!(key.name, value, "value = {value}");
        }
    }

    #[test]
    fn property_key_display_and_from_str_roundtrip() {
        let key = PropertyKey::new("display", "zoom");
        assert_eq!(key.to_string(), "display.zoom");
        assert_eq!("display.zoom".parse::<PropertyKey>().unwrap(), key);
        assert_eq!(PropertyKey::from("display.zoom"), key);

        let key: PropertyKey = "zoom".parse().unwrap();
        assert_eq!(key.namespace, "default");
        assert_eq!(key.name, "zoom");
    }

    #[test]
    fn extension_property_supports_keys() {
        let mut properties = ExtensionProperty::new();
        let key = PropertyKey::new("display", "zoom");
        let value = Heddle::U32(3);

        assert!(properties.set_by_key(&key, value.clone()).is_none());
        assert_eq!(properties.get_by_key(&key), Some(&value));
        assert_eq!(properties.get("display.zoom"), Some(&value));
        assert_eq!(properties.remove_by_key(&key), Some(value));
        assert!(properties.get_by_key(&key).is_none());
    }
}
