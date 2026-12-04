//! RON + zstd 圧縮形式の Weaverail プロジェクトファイルを読み書きするモジュール。

use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
};

use weaverail_model::project::WeaverailProject;

use crate::{ProjectFormatVersion, WeaverailIoError};

const MAGIC_NUMBER: &[u8; 4] = b"#WVR";

/// マジックナンバーが一致しているか
fn check_magic_number(magic: &[u8; 4]) -> bool {
    magic == MAGIC_NUMBER
}

/// ファイルが Weaverail プロジェクトであるかどうか
pub fn is_file_weaverail(path: &Path) -> io::Result<bool> {
    let mut file = File::open(path)?;
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)?;
    Ok(check_magic_number(&magic))
}

/// `.wvr` から WeaverailProject を読み込む。
pub fn read_file(path: &Path) -> Result<WeaverailProject, WeaverailIoError> {
    let mut file = File::open(path)?;
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)?;
    if !check_magic_number(&magic) {
        return Err(WeaverailIoError::InvalidMagicNumber);
    }
    let mut format_version = [0u8; 4];
    file.read_exact(&mut format_version)?;
    let format_version = u32::from_be_bytes(format_version);
    if format_version != ProjectFormatVersion::V01 as u32 {
        return Err(WeaverailIoError::UnsupportedFormatVersion);
    }

    let decompressed = zstd::decode_all(file)?;
    let project: WeaverailProject = ron::de::from_reader(decompressed.as_slice())?;
    let report = weaverail_operation::validate_project(&project);
    if !report.is_ok() {
        project.validate()?;
    }

    Ok(project)
}

/// WeaverailProject を `.wvr` に書き出す。
pub fn write_file(path: &Path, project: &WeaverailProject) -> Result<(), WeaverailIoError> {
    let report = weaverail_operation::validate_project(project);
    if !report.is_ok() {
        project.validate()?;
    }

    let body = ron::ser::to_string(project)?;
    let compressed = zstd::encode_all(body.as_bytes(), 0)?;

    let mut file = File::create(path)?;
    file.write_all(MAGIC_NUMBER)?;
    file.write_all(&(ProjectFormatVersion::V01 as u32).to_be_bytes())?;
    file.write_all(&compressed)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn write_read() {
        let test_data = weaverail_testdata::project::get_test_data();
        let path = PathBuf::from("./test.wvr");
        write_file(&path, &test_data).unwrap();
        assert!(is_file_weaverail(&path).unwrap());
        let loaded = read_file(&path).unwrap();
        assert_eq!(loaded, test_data);
    }
}
