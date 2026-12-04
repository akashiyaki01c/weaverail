//! ディレクトリ形式の Weaverail プロジェクトファイルを読み書きするモジュール。

use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use ron::ser::PrettyConfig;
use weaverail_model::{
    error::ModelError,
    model::{
        DiagramViewSettingsId, Line, LineId, LineSegment, LineSegmentId, Station, StationId,
        TemplateTrain, TemplateTrainId, Timetable, TimetableId, Track, TrackId, Train, TrainId,
        TrainType, TrainTypeId,
    },
    project::WeaverailProject,
};

use crate::{
    ProjectFormatVersion, WeaverailIoError,
    directory::model::{PathSettings, ProjectDirectory, ProjectHeader},
};

mod model;

fn pretty_config() -> PrettyConfig {
    PrettyConfig::new()
        .new_line("\n")
        .indentor("\t")
        .number_suffixes(true)
        .escape_strings(true)
        .struct_names(true)
}

fn read_ron<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, WeaverailIoError> {
    let text = std::fs::read_to_string(path)?;
    Ok(ron::de::from_str(&text)?)
}

fn write_ron<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), WeaverailIoError> {
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let text = ron::ser::to_string_pretty(value, pretty_config())?;
    std::fs::write(path, text)?;
    Ok(())
}

fn read_collection_dir<T, K>(dir: &Path) -> Result<IndexMap<K, T>, WeaverailIoError>
where
    T: serde::de::DeserializeOwned + HasId<K>,
    K: serde::de::DeserializeOwned + Eq + std::hash::Hash,
{
    let mut result = IndexMap::new();
    if !dir.exists() {
        return Ok(result);
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("ron") {
            continue;
        }
        let value: T = read_ron(&path)?;
        result.insert(value.id(), value);
    }
    Ok(result)
}

trait HasId<K> {
    fn id(&self) -> K;
}

/// ディレクトリ形式から WeaverailProject を読み込む。
pub fn read_file(path: &Path) -> Result<WeaverailProject, WeaverailIoError> {
    let directory: ProjectDirectory = read_ron(&path.join("project.ron"))?;
    if directory.format_version != ProjectFormatVersion::V01 as u32 {
        return Err(WeaverailIoError::UnsupportedFormatVersion);
    }
    let paths = directory.path;
    let header = directory.header;

    let mut project = WeaverailProject {
        metadata: header.metadata,
        id_issuer: header.id_issuer,
        version: header.version,
        properties: header.properties,
        ..Default::default()
    };

    project.railway.stations = read_ron(&path.join(paths.stations_path))?;
    project.railway.tracks = read_ron(&path.join(paths.tracks_path))?;
    project.railway.segments = read_ron(&path.join(paths.segments_path))?;
    project.railway.lines = read_ron(&path.join(paths.lines_path))?;
    project.railway.train_types = read_ron(&path.join(paths.train_types_path))?;
    project.railway.template_trains = read_ron(&path.join(paths.template_trains_path))?;
    let headway_path = path.join(paths.headway_path);
    if headway_path.exists() {
        project.railway.headway = read_ron(&headway_path)?;
    }
    project.railway.timetables =
        read_collection_dir::<Timetable, TimetableId>(&path.join(paths.timetables_dir))?;

    let trains_dir = path.join(paths.trains_dir);
    if trains_dir.exists() {
        for entry in std::fs::read_dir(trains_dir)? {
            let entry = entry?;
            let file_path = entry.path();
            if file_path.extension().and_then(|ext| ext.to_str()) != Some("ron") {
                continue;
            }
            let trains: Vec<Train> = read_ron(&file_path)?;
            for train in trains {
                project.railway.trains.insert(train.id, train);
            }
        }
    }

    project.views.diagram_views = read_ron(&path.join(paths.diagram_views_path))?;
    let report = weaverail_operation::validate_project(&project);
    if !report.is_ok() {
        project.validate()?;
    }

    Ok(project)
}

/// WeaverailProject をディレクトリ形式で書き出す。
pub fn write_file(path: &PathBuf, project: &WeaverailProject) -> Result<(), WeaverailIoError> {
    let report = weaverail_operation::validate_project(project);
    if !report.is_ok() {
        project.validate()?;
    }

    let paths = PathSettings::default();
    let directory = ProjectDirectory {
        format_version: ProjectFormatVersion::V01 as u32,
        header: ProjectHeader {
            metadata: project.metadata.clone(),
            id_issuer: project.id_issuer.clone(),
            version: project.version,
            properties: project.properties.clone(),
        },
        path: paths.clone(),
    };
    write_ron(&path.join("project.ron"), &directory)?;

    write_ron(&path.join(paths.stations_path), &project.railway.stations)?;
    write_ron(&path.join(paths.tracks_path), &project.railway.tracks)?;
    write_ron(&path.join(paths.segments_path), &project.railway.segments)?;
    write_ron(&path.join(paths.lines_path), &project.railway.lines)?;
    write_ron(
        &path.join(paths.train_types_path),
        &project.railway.train_types,
    )?;
    write_ron(
        &path.join(paths.template_trains_path),
        &project.railway.template_trains,
    )?;
    write_ron(&path.join(paths.headway_path), &project.railway.headway)?;
    write_ron(
        &path.join(paths.diagram_views_path),
        &project.views.diagram_views,
    )?;

    for (id, timetable) in &project.railway.timetables {
        let file_name = format!("{}.ron", id);
        write_ron(&path.join(&paths.timetables_dir).join(file_name), timetable)?;
    }

    for timetable_id in project.railway.timetables.keys() {
        let trains: Vec<&Train> = project
            .railway
            .trains
            .values()
            .filter(|train| train.timetable_id == *timetable_id)
            .collect();
        let file_name = format!("{}.ron", timetable_id);
        write_ron(&path.join(&paths.trains_dir).join(file_name), &trains)?;
    }

    Ok(())
}

impl HasId<TimetableId> for Timetable {
    fn id(&self) -> TimetableId {
        self.id
    }
}

#[allow(dead_code)]
fn _type_markers(
    _: StationId,
    _: TrackId,
    _: LineSegmentId,
    _: LineId,
    _: TrainTypeId,
    _: TemplateTrainId,
    _: TrainId,
    _: DiagramViewSettingsId,
    _: Station,
    _: Track,
    _: LineSegment,
    _: Line,
    _: TrainType,
    _: TemplateTrain,
) -> Result<(), ModelError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_read() {
        let test_data = weaverail_testdata::project::get_test_data();
        let path = PathBuf::from("./test.wvd");
        write_file(&path, &test_data).unwrap();
        let loaded = read_file(&path).unwrap();
        assert_eq!(loaded, test_data);
    }
}
