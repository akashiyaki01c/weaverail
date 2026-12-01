use thiserror::Error;
use weaverail_model::error::ModelError;

pub mod directory;
pub mod ron_compressed_zstd;

/// 新しい Weaverail プロジェクト形式のバージョン。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProjectFormatVersion {
    V01 = 1,
}

#[derive(Error, Debug)]
pub enum WeaverailIoError {
    #[error("File is invalid format")]
    InvalidMagicNumber,
    #[error("unsupported format version")]
    UnsupportedFormatVersion,
    #[error("io error")]
    Io(#[from] std::io::Error),
    #[error("weaverail model error")]
    ModelError(#[from] ModelError),
    #[error("ron deserializing error")]
    RonDeserializeError(#[from] ron::de::SpannedError),
    #[error("ron serializing error")]
    RonSerializeError(#[from] ron::error::Error),
}

/// Weaverailの保存形式を表す列挙体
pub enum ProjectFormat {
    /// RONファイルをzstdで圧縮した形式
    RonCompressedZstd,
    /// ディレクトリ形式
    Directory,
}
