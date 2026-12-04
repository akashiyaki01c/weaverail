//! RNA の動的アクセス機構の一部として、オブジェクトやフィールドへのパスを扱う。

use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::identity::ObjectId;

pub use crate::primitives::heddle::Heddle;

/// パスの構成要素。
#[derive(ts_rs::TS, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PathSegment {
    /// プロジェクト直下のデータ区分
    Root(String),
    /// ObjectId による参照
    Object(ObjectId),
    /// フィールド名
    Field(String),
    /// 配列・リストの添字
    Index(usize),
}

/// 構造化されたオブジェクトパス。
#[derive(ts_rs::TS, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ObjectPath(pub Vec<PathSegment>);

impl ObjectPath {
    /// 空のパスを作成する。
    pub fn new() -> Self {
        Self(Vec::new())
    }

    /// ルート要素を持つパスを作成する。
    pub fn root(name: impl Into<String>) -> Self {
        Self(vec![PathSegment::Root(name.into())])
    }

    /// フィールド要素を追加したパスを返す。
    pub fn push_field(mut self, name: impl Into<String>) -> Self {
        self.0.push(PathSegment::Field(name.into()));
        self
    }

    /// オブジェクト要素を追加したパスを返す。
    pub fn push_object(mut self, id: ObjectId) -> Self {
        self.0.push(PathSegment::Object(id));
        self
    }

    /// 添字要素を追加したパスを返す。
    pub fn push_index(mut self, index: usize) -> Self {
        self.0.push(PathSegment::Index(index));
        self
    }

    /// パスを構成する要素のスライスを返す。
    pub fn segments(&self) -> &[PathSegment] {
        &self.0
    }
}

impl std::fmt::Display for ObjectPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, segment) in self.0.iter().enumerate() {
            match segment {
                PathSegment::Root(name) => {
                    if index > 0 {
                        write!(f, ".")?;
                    }
                    write!(f, "{name}")?;
                }
                PathSegment::Object(id) => write!(f, "[{id}]")?,
                PathSegment::Field(name) => write!(f, ".{name}")?,
                PathSegment::Index(index) => write!(f, "[{index}]")?,
            }
        }
        Ok(())
    }
}

/// パス解析のエラー。
#[derive(Clone, PartialEq, Eq, Debug, thiserror::Error)]
pub enum PathError {
    #[error("empty path")]
    Empty,
    #[error("invalid path: {0}")]
    Invalid(String),
}

impl FromStr for ObjectPath {
    type Err = PathError;

    /// `RailwayData.Stations[STA_1].Name` 形式のパスを解析する。
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.trim();
        if input.is_empty() {
            return Err(PathError::Empty);
        }

        let mut segments = Vec::new();
        let mut rest = input;

        if let Some((head, tail)) = rest.split_once('.') {
            segments.push(PathSegment::Root(head.to_string()));
            rest = tail;
        } else if let Some(index) = rest.find('[') {
            segments.push(PathSegment::Root(rest[..index].to_string()));
            rest = &rest[index..];
        } else {
            return Err(PathError::Invalid(input.to_string()));
        }

        while !rest.is_empty() {
            if !rest.starts_with('.') && !rest.starts_with('[') {
                let end = rest
                    .find(|c| c == '.' || c == '[')
                    .unwrap_or(rest.len());
                let name = &rest[..end];
                if name.is_empty() {
                    return Err(PathError::Invalid(input.to_string()));
                }
                segments.push(PathSegment::Field(name.to_string()));
                rest = &rest[end..];
            } else if let Some(stripped) = rest.strip_prefix('.') {
                let end = stripped
                    .find(|c| c == '.' || c == '[')
                    .unwrap_or(stripped.len());
                let name = &stripped[..end];
                if name.is_empty() {
                    return Err(PathError::Invalid(input.to_string()));
                }
                segments.push(PathSegment::Field(name.to_string()));
                rest = &stripped[end..];
            } else if let Some(stripped) = rest.strip_prefix('[') {
                let end = stripped
                    .find(']')
                    .ok_or_else(|| PathError::Invalid(input.to_string()))?;
                let key = &stripped[..end];
                if let Ok(index) = key.parse::<usize>() {
                    segments.push(PathSegment::Index(index));
                } else if let Ok(id) = key.parse::<ObjectId>() {
                    segments.push(PathSegment::Object(id));
                } else {
                    segments.push(PathSegment::Field(key.to_string()));
                }
                rest = &stripped[end + 1..];
            } else {
                return Err(PathError::Invalid(input.to_string()));
            }
        }

        Ok(Self(segments))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_display() {
        let path: ObjectPath = "RailwayData.Stations[STA_1].Name".parse().unwrap();
        assert_eq!(
            path.segments(),
            &[
                PathSegment::Root("RailwayData".to_string()),
                PathSegment::Field("Stations".to_string()),
                PathSegment::Object(ObjectId::new(
                    crate::identity::ObjectKind::Station,
                    1,
                )),
                PathSegment::Field("Name".to_string()),
            ]
        );
        assert_eq!(path.to_string(), "RailwayData.Stations[STA_1].Name");
    }

    #[test]
    fn build_structurally() {
        let id = ObjectId::new(crate::identity::ObjectKind::Station, 1);
        let path = ObjectPath::root("RailwayData")
            .push_field("Stations")
            .push_object(id)
            .push_field("Name");
        assert_eq!(path.segments().len(), 4);
    }
}
