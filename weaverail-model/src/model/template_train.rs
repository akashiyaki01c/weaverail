//! Weaverail上の「テンプレート列車」を表すデータ構造を定義するモジュールであり、以下のモデルの定義を内包する
//! - TemplateTrain (テンプレート列車)
//!   - TemplateTrainSegment (テンプレート列車の駅間情報)
//!   - TemplateTrainStation (テンプレート列車の駅情報)
//!     - StopType (停車種別)

use indexmap::map::Entry;

use serde::{Deserialize, Serialize};

use crate::path::Heddle;
use crate::{
    error::ModelError,
    model::{
        ExtensionProperty, PropertiableObject, RailwayData,
        line_segment::{LineSegment, LineSegmentId},
        station::{Station, StationId},
        time::Time,
        track::{Track, TrackId},
        train_type::{TrainType, TrainTypeId},
    },
    weaverail_id,
};

weaverail_id!(TemplateTrainId, "TTR_", TemplateTrain);

/// Weaverail上の1つのテンプレート列車を表す構造体
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Default,
    Serialize,
    Deserialize,
)]
pub struct TemplateTrain {
    /// 識別ID
    pub id: TemplateTrainId,
    /// テンプレート列車名 (例: "本線下り普通列車")
    pub name: String,
    /// 列車種別ID
    pub train_type_id: TrainTypeId,
    /// 開始駅情報
    pub start_station: TemplateTrainStation,
    /// 駅間/駅情報の一覧
    pub segments: Vec<TemplateTrainSection>,
    /// 拡張プロパティ
    pub properties: ExtensionProperty,
}
impl TemplateTrain {
    /// 列車種別を取得する関数
    /// 計算量は `O(1)`
    pub fn train_type<'a>(&self, root: &'a RailwayData) -> Result<&'a TrainType, ModelError> {
        root.train_types
            .get(&self.train_type_id)
            .ok_or(ModelError::ObjectNotFound)
    }

    /// テンプレート列車が指定駅間を参照しているか
    pub fn contains_segment(&self, segment_id: LineSegmentId) -> bool {
        self.segments
            .iter()
            .any(|section| section.segment.segment_id == segment_id)
    }

    /// 全ての駅を取得する関数
    pub fn get_stations(&self) -> Vec<&TemplateTrainStation> {
        std::iter::once(&self.start_station)
            .chain(self.segments.iter().map(|section| &section.station))
            .collect()
    }

    /// 指定区間の全ての駅を取得する関数
    pub fn get_filtered_stations(
        &self,
        start_station_id: StationId,
        end_station_id: StationId,
    ) -> Result<Vec<&TemplateTrainStation>, ModelError> {
        let (start_station, segments) =
            self.get_filtered_segment(start_station_id, end_station_id)?;
        Ok(std::iter::once(start_station)
            .chain(segments.iter().map(|section| &section.station))
            .collect())
    }

    /// 指定の駅が含まれているか
    pub fn contains_station(&self, station_id: StationId) -> bool {
        let stations = self.get_stations();
        stations
            .iter()
            .any(|station| station.station_id == station_id)
    }

    /// 指定の駅が含まれているか
    pub fn contains_track(&self, track_id: TrackId) -> bool {
        let stations = self.get_stations();
        stations.iter().any(|station| station.track_id == track_id)
    }

    /// 指定の駅が何番目にあるか
    pub fn get_station_index(&self, station_id: StationId) -> Result<usize, ModelError> {
        let stations = self.get_stations();
        stations
            .iter()
            .position(|station| station.station_id == station_id)
            .ok_or(ModelError::ObjectNotFound)
    }

    /// 指定の駅間を抽出して返す関数
    pub fn get_filtered_segment(
        &self,
        start_station_id: StationId,
        end_station_id: StationId,
    ) -> Result<(&TemplateTrainStation, Vec<&TemplateTrainSection>), ModelError> {
        // 対象駅がない場合
        if !self.contains_station(start_station_id) || !self.contains_station(end_station_id) {
            return Err(ModelError::ObjectNotFound);
        }

        let first_index = self.get_station_index(start_station_id)?;
        let end_index = self.get_station_index(end_station_id)?;
        let first_station = if first_index == 0 {
            &self.start_station
        } else {
            &self
                .segments
                .get(first_index - 1)
                .ok_or(ModelError::ObjectNotFound)?
                .station
        };

        let mut segments: Vec<_> = Vec::new();
        for i in (first_index)..end_index {
            let section = self.segments.get(i).ok_or(ModelError::ObjectNotFound)?;
            segments.push(section);
        }

        Ok((first_station, segments))
    }

    /// 指定の駅間を抽出してイテレータを返す関数
    pub fn get_filtered_segment_iter(
        &self,
        start_station_id: StationId,
        end_station_id: StationId,
    ) -> Result<
        Vec<(
            &TemplateTrainStation,
            &TemplateTrainSegment,
            &TemplateTrainStation,
        )>,
        ModelError,
    > {
        let segments = self.get_filtered_segment(start_station_id, end_station_id)?;
        let mut result = Vec::new();

        let get_station_by_index = |index: isize| {
            if index < 0 {
                Ok(segments.0)
            } else {
                Ok(&segments
                    .1
                    .get(index as usize)
                    .ok_or(ModelError::ObjectNotFound)?
                    .station)
            }
        };

        for i in 0..segments.1.len() {
            let start = get_station_by_index(i as isize - 1)?;
            let segment = &segments.1.get(i).ok_or(ModelError::ObjectNotFound)?.segment;
            let end = &segments.1.get(i).ok_or(ModelError::ObjectNotFound)?.station;
            if segment.is_reversed {
                result.push((end, segment, start));
            } else {
                result.push((start, segment, end));
            }
        }
        Ok(result)
    }

    /// 先頭の駅を返す関数
    pub fn first_station(&self) -> Result<&TemplateTrainStation, ModelError> {
        Ok(&self.start_station)
    }

    /// 末尾の駅を返す関数
    pub fn last_station(&self) -> Result<&TemplateTrainStation, ModelError> {
        if self.segments.is_empty() {
            Ok(&self.start_station)
        } else {
            Ok(&self.segments.last().ok_or(ModelError::Empty)?.station)
        }
    }
}
impl PropertiableObject for TemplateTrain {
    fn get_property(&self, id: &str) -> Option<&Heddle> {
        self.properties.get(id)
    }

    fn set_property(&mut self, id: &str, value: Heddle) -> Option<Heddle> {
        self.properties.set(id, value)
    }

    fn remove_property(&mut self, id: &str) -> Option<Heddle> {
        self.properties.remove(id)
    }
}
impl RailwayData {
    /// テンプレート列車を追加する関数
    /// 既に同一IDのテンプレート列車が存在している場合はエラーを返す
    pub fn add_template_train(&mut self, template_train: TemplateTrain) -> Result<(), ModelError> {
        match self.template_trains.entry(template_train.id) {
            Entry::Vacant(entry) => {
                entry.insert(template_train);
                Ok(())
            }
            Entry::Occupied(_) => Err(ModelError::DuplicateKey),
        }
    }

    /// テンプレート列車を削除する関数
    /// 計算オーダは `O(references scan)`
    /// 指定IDのテンプレート列車が存在しない場合はエラーを返す
    /// 他オブジェクトから参照されている場合はエラーを返す
    pub fn delete_template_train(
        &mut self,
        template_train_id: TemplateTrainId,
    ) -> Result<TemplateTrain, ModelError> {
        self.ensure_not_referenced(crate::identity::ObjectId::from(template_train_id))?;
        self.template_trains
            .shift_remove(&template_train_id)
            .ok_or(ModelError::ObjectNotFound)
    }

    /// テンプレート列車名からテンプレート列車を検索する関数
    /// 見つからない場合は None を返す
    pub fn find_template_train_by_name(&self, template_train_name: &str) -> Option<&TemplateTrain> {
        self.template_trains
            .values()
            .find(|template_train| template_train.name == template_train_name)
    }

    /// テンプレート列車の末尾に駅間を追加する関数
    pub fn push_back_template_segment(
        &mut self,
        template_train_id: TemplateTrainId,
        template_segment: TemplateTrainSegment,
        template_station: TemplateTrainStation,
    ) -> Result<(), ModelError> {
        let (start_station_id, end_station_id) = {
            let segment = template_segment.segment(self)?;
            (segment.start_station, segment.end_station)
        };
        let template_train = self
            .template_trains
            .get_mut(&template_train_id)
            .ok_or(ModelError::ObjectNotFound)?;
        let last_station = template_train.last_station()?.station_id;
        let is_valid_station = if template_segment.is_reversed {
            end_station_id == last_station
        } else {
            start_station_id == last_station
        };
        if !is_valid_station {
            return Err(ModelError::Error);
        }

        template_train.segments.push(TemplateTrainSection {
            segment: template_segment,
            station: template_station,
        });

        Ok(())
    }

    /// テンプレート列車の先頭に駅間を追加する関数
    pub fn push_front_template_segment(
        &mut self,
        template_train_id: TemplateTrainId,
        template_segment: TemplateTrainSegment,
        template_station: TemplateTrainStation,
    ) -> Result<(), ModelError> {
        let (start_station_id, end_station_id) = {
            let segment = template_segment.segment(self)?;
            (segment.start_station, segment.end_station)
        };
        let template_train = self
            .template_trains
            .get_mut(&template_train_id)
            .ok_or(ModelError::ObjectNotFound)?;
        let first_station = template_train.first_station()?.station_id;
        let is_valid_station = if template_segment.is_reversed {
            start_station_id == first_station
        } else {
            end_station_id == first_station
        };
        if !is_valid_station {
            return Err(ModelError::Error);
        }

        template_train.segments.insert(
            0,
            TemplateTrainSection {
                segment: template_segment,
                station: template_station,
            },
        );

        Ok(())
    }

    /// テンプレート列車の末尾の駅間を削除する関数
    /// 列車がテンプレート列車の該当駅を参照している場合はエラーを返す
    pub fn pop_back_template_segment(
        &mut self,
        template_train_id: TemplateTrainId,
    ) -> Result<(), ModelError> {
        let template_train = self
            .template_trains
            .get_mut(&template_train_id)
            .ok_or(ModelError::ObjectNotFound)?;
        let last = template_train.last_station()?.station_id;
        let is_referenced = self
            .trains
            .values()
            .filter(|train| train.contain_template_train(template_train.id))
            .any(|train| {
                train
                    .template_segments
                    .iter()
                    .any(|seg| seg.start_station_id == last || seg.end_station_id == last)
            });
        if is_referenced {
            return Err(ModelError::ExternalReferenced);
        }

        template_train.segments.pop();
        Ok(())
    }

    /// テンプレート列車の先頭の駅間を削除する関数
    /// 列車がテンプレート列車の該当駅を参照している場合はエラーを返す
    pub fn pop_front_template_segment(
        &mut self,
        template_train_id: TemplateTrainId,
    ) -> Result<(), ModelError> {
        let template_train = self
            .template_trains
            .get_mut(&template_train_id)
            .ok_or(ModelError::ObjectNotFound)?;
        let first = template_train.first_station()?.station_id;
        let is_referenced = self
            .trains
            .values()
            .filter(|train| train.contain_template_train(template_train.id))
            .any(|train| {
                train
                    .template_segments
                    .iter()
                    .any(|seg| seg.start_station_id == first || seg.end_station_id == first)
            });
        if is_referenced {
            return Err(ModelError::ExternalReferenced);
        }

        template_train.segments.remove(0);
        Ok(())
    }

    /// 指定した駅間に関連するテンプレート駅間情報を取得する。
    pub fn get_template_segments(&self, id: LineSegmentId) -> Vec<&TemplateTrainSegment> {
        let mut result = vec![];
        for train in self.template_trains.values() {
            for section in &train.segments {
                if section.segment.segment_id == id {
                    result.push(&section.segment)
                }
            }
        }
        result
    }

    /// テンプレート列車データが正常な値であるかを検証する
    pub fn validate_template_train(
        &self,
        template_train_id: TemplateTrainId,
    ) -> Result<(), ModelError> {
        let template_train = self
            .template_trains
            .get(&template_train_id)
            .ok_or(ModelError::ObjectNotFound)?;
        for section in template_train.segments.as_slice() {
            let station = &section.station;
            let segment = &section.segment;

            let _ = self
                .stations
                .get(&station.station_id)
                .ok_or(ModelError::ObjectNotFound)?;
            let _ = self
                .tracks
                .get(&station.track_id)
                .ok_or(ModelError::ObjectNotFound)?;
            let _ = self
                .segments
                .get(&segment.segment_id)
                .ok_or(ModelError::ObjectNotFound)?;
        }
        {
            let station = &template_train.start_station;
            let _ = self
                .stations
                .get(&station.station_id)
                .ok_or(ModelError::ObjectNotFound)?;
            let _ = self
                .tracks
                .get(&station.track_id)
                .ok_or(ModelError::ObjectNotFound)?;
        }

        Ok(())
    }
}

// (segment, station)の代替
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Default,
    Serialize,
    Deserialize,
)]
pub struct TemplateTrainSection {
    pub segment: TemplateTrainSegment,
    pub station: TemplateTrainStation,
}

weaverail_id!(TemplateTrainSegmentId, "TSG_", TemplateTrainSegment);

/// Weaverail上のテンプレート列車の駅間情報を表す構造体
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Default,
    Serialize,
    Deserialize,
)]
pub struct TemplateTrainSegment {
    /// 識別ID
    pub id: TemplateTrainSegmentId,
    /// 駅間ID
    pub segment_id: LineSegmentId,
    /// 駅間が反転しているか
    pub is_reversed: bool,
    /// 基準運転時分
    pub running_time: Time,
    /// 拡張プロパティ
    pub properties: ExtensionProperty,
}
impl TemplateTrainSegment {
    /// 駅間を取得する関数
    /// 計算量は `O(1)`
    pub fn segment<'a>(&self, root: &'a RailwayData) -> Result<&'a LineSegment, ModelError> {
        root.segments
            .get(&self.segment_id)
            .ok_or(ModelError::ObjectNotFound)
    }

    /// 駅間を取得する関数
    /// 計算量は `O(1)`
    pub fn segment_with_reversed<'a>(
        &self,
        root: &'a RailwayData,
    ) -> Result<(&'a LineSegment, bool), ModelError> {
        let result = root
            .segments
            .get(&self.segment_id)
            .ok_or(ModelError::ObjectNotFound)?;

        Ok((result, self.is_reversed))
    }
}
impl PropertiableObject for TemplateTrainSegment {
    fn get_property(&self, id: &str) -> Option<&Heddle> {
        self.properties.get(id)
    }

    fn set_property(&mut self, id: &str, value: Heddle) -> Option<Heddle> {
        self.properties.set(id, value)
    }

    fn remove_property(&mut self, id: &str) -> Option<Heddle> {
        self.properties.remove(id)
    }
}

weaverail_id!(TemplateTrainStationId, "TST_", TemplateTrainStation);

/// Weaverail上のテンプレート列車の駅情報を表す構造体
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Default,
    Serialize,
    Deserialize,
)]
pub struct TemplateTrainStation {
    /// 識別ID
    pub id: TemplateTrainStationId,
    /// 駅ID
    pub station_id: StationId,
    /// 駅到着番線ID
    pub track_id: TrackId,
    /// 停車時間
    pub stop_time: StopType,
    /// 拡張プロパティ
    pub properties: ExtensionProperty,
}
impl TemplateTrainStation {
    /// 駅を取得する関数
    /// 計算量は `O(1)`
    pub fn station<'a>(&self, root: &'a RailwayData) -> Result<&'a Station, ModelError> {
        root.stations
            .get(&self.station_id)
            .ok_or(ModelError::ObjectNotFound)
    }
    /// 番線を取得する関数
    /// 計算量は `O(1)`
    pub fn track<'a>(&self, root: &'a RailwayData) -> Result<&'a Track, ModelError> {
        root.tracks
            .get(&self.track_id)
            .ok_or(ModelError::ObjectNotFound)
    }
}
impl PropertiableObject for TemplateTrainStation {
    fn get_property(&self, id: &str) -> Option<&Heddle> {
        self.properties.get(id)
    }

    fn set_property(&mut self, id: &str, value: Heddle) -> Option<Heddle> {
        self.properties.set(id, value)
    }

    fn remove_property(&mut self, id: &str) -> Option<Heddle> {
        self.properties.remove(id)
    }
}

/// テンプレート列車の停車種別を表す列挙体
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Serialize,
    Deserialize,
    strum::EnumString,
    strum::Display,
)]
pub enum StopType {
    /// 停車（停車時分）
    Stop(Time),
    /// 通過
    Pass,
}
impl Default for StopType {
    fn default() -> Self {
        Self::Stop(Time::new(0, 0, 30))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::id::WeaverailId;

    /// TemplateTrain の生成と基本プロパティが正しく設定されることをテスト
    #[test]
    fn test_template_train_creation() {
        let template_train_id = TemplateTrainId::new(WeaverailId::new(1));
        let train_type_id = TrainTypeId::new(WeaverailId::new(1));
        let start_station_id = StationId::new(WeaverailId::new(1));
        let track_id = TrackId::new(WeaverailId::new(1));

        let start_station = TemplateTrainStation {
            id: TemplateTrainStationId::new(WeaverailId::new(1)),
            station_id: start_station_id,
            track_id,
            stop_time: StopType::Stop(Time::new(0, 0, 0)),
            properties: ExtensionProperty::new(),
        };

        let template_train = TemplateTrain {
            id: template_train_id,
            name: "本線下り普通".to_string(),
            train_type_id,
            start_station: start_station.clone(),
            segments: Vec::new(),
            properties: ExtensionProperty::new(),
        };

        assert_eq!(template_train.id, template_train_id);
        assert_eq!(template_train.name, "本線下り普通");
        assert_eq!(template_train.train_type_id, train_type_id);
        assert_eq!(template_train.start_station, start_station);
        assert_eq!(template_train.segments.len(), 0);
    }

    /// TemplateTrain の名前が正しく設定・変更されることをテスト
    #[test]
    fn test_template_train_name_change() {
        let template_train_id = TemplateTrainId::new(WeaverailId::new(1));
        let train_type_id = TrainTypeId::new(WeaverailId::new(1));
        let start_station = TemplateTrainStation {
            id: TemplateTrainStationId::new(WeaverailId::new(1)),
            station_id: StationId::new(WeaverailId::new(1)),
            track_id: TrackId::new(WeaverailId::new(1)),
            stop_time: StopType::Stop(Time::new(0, 0, 0)),
            properties: ExtensionProperty::new(),
        };

        let mut template_train = TemplateTrain {
            id: template_train_id,
            name: "本線下り普通".to_string(),
            train_type_id,
            start_station,
            segments: Vec::new(),
            properties: ExtensionProperty::new(),
        };

        assert_eq!(template_train.name, "本線下り普通");

        template_train.name = "支線下り急行".to_string();
        assert_eq!(template_train.name, "支線下り急行");
    }

    /// RailwayData に TemplateTrain を追加・削除できることをテスト
    #[test]
    fn test_add_and_delete_template_train() {
        let mut root = RailwayData::default();
        let template_train_id = TemplateTrainId::new(WeaverailId::new(1));
        let train_type_id = TrainTypeId::new(WeaverailId::new(1));
        let start_station = TemplateTrainStation {
            id: TemplateTrainStationId::new(WeaverailId::new(1)),
            station_id: StationId::new(WeaverailId::new(1)),
            track_id: TrackId::new(WeaverailId::new(1)),
            stop_time: StopType::Stop(Time::new(0, 0, 0)),
            properties: ExtensionProperty::new(),
        };

        let template_train = TemplateTrain {
            id: template_train_id,
            name: "本線下り普通".to_string(),
            train_type_id,
            start_station,
            segments: Vec::new(),
            properties: ExtensionProperty::new(),
        };

        // 追加テスト
        assert!(root.add_template_train(template_train.clone()).is_ok());
        assert_eq!(root.template_trains.len(), 1);

        // 削除テスト
        let removed = root.delete_template_train(template_train_id);
        assert!(removed.is_ok());
        assert_eq!(removed.unwrap().name, "本線下り普通");
        assert_eq!(root.template_trains.len(), 0);
    }

    /// 同一IDの TemplateTrain を2つ追加しようとするとエラーになることをテスト
    #[test]
    fn test_duplicate_template_train_id_error() {
        let mut root = RailwayData::default();
        let template_train_id = TemplateTrainId::new(WeaverailId::new(1));
        let train_type_id = TrainTypeId::new(WeaverailId::new(1));
        let start_station = TemplateTrainStation {
            id: TemplateTrainStationId::new(WeaverailId::new(1)),
            station_id: StationId::new(WeaverailId::new(1)),
            track_id: TrackId::new(WeaverailId::new(1)),
            stop_time: StopType::Stop(Time::new(0, 0, 0)),
            properties: ExtensionProperty::new(),
        };

        let template_train1 = TemplateTrain {
            id: template_train_id,
            name: "本線下り普通".to_string(),
            train_type_id,
            start_station: start_station.clone(),
            segments: Vec::new(),
            properties: ExtensionProperty::new(),
        };

        let template_train2 = TemplateTrain {
            id: template_train_id,
            name: "支線下り急行".to_string(),
            train_type_id,
            start_station,
            segments: Vec::new(),
            properties: ExtensionProperty::new(),
        };

        assert!(root.add_template_train(template_train1).is_ok());

        let result = root.add_template_train(template_train2);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ModelError::DuplicateKey);
        assert_eq!(root.template_trains.len(), 1);
    }

    /// 存在しない TemplateTrain ID を削除しようとするとエラーになることをテスト
    #[test]
    fn test_delete_nonexistent_template_train() {
        let mut root = RailwayData::default();
        let template_train_id = TemplateTrainId::new(WeaverailId::new(1));

        let result = root.delete_template_train(template_train_id);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ModelError::ObjectNotFound);
    }

    /// TemplateTrain の拡張プロパティを取得・設定・削除できることをテスト
    #[test]
    fn test_template_train_properties() {
        let template_train_id = TemplateTrainId::new(WeaverailId::new(1));
        let train_type_id = TrainTypeId::new(WeaverailId::new(1));
        let start_station = TemplateTrainStation {
            id: TemplateTrainStationId::new(WeaverailId::new(1)),
            station_id: StationId::new(WeaverailId::new(1)),
            track_id: TrackId::new(WeaverailId::new(1)),
            stop_time: StopType::Stop(Time::new(0, 0, 0)),
            properties: ExtensionProperty::new(),
        };

        let mut template_train = TemplateTrain {
            id: template_train_id,
            name: "本線下り普通".to_string(),
            train_type_id,
            start_station,
            segments: Vec::new(),
            properties: ExtensionProperty::new(),
        };

        let value = Heddle::String("limited".to_string());
        let result = template_train.set_property("service_type", value.clone());
        assert!(result.is_none());

        let retrieved = template_train.get_property("service_type");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap(), &value);

        let removed = template_train.remove_property("service_type");
        assert!(removed.is_some());
        assert!(template_train.get_property("service_type").is_none());
    }

    /// TemplateTrain が複数追加・削除できることをテスト
    #[test]
    fn test_multiple_template_trains() {
        let mut root = RailwayData::default();
        let train_type_id = TrainTypeId::new(WeaverailId::new(1));
        let mut template_train_ids = Vec::new();

        for i in 1..=3 {
            let template_train_id = TemplateTrainId::new(WeaverailId::new(i));
            let start_station = TemplateTrainStation {
                id: TemplateTrainStationId::new(WeaverailId::new(i)),
                station_id: StationId::new(WeaverailId::new(i)),
                track_id: TrackId::new(WeaverailId::new(i)),
                stop_time: StopType::Stop(Time::new(0, 0, 0)),
                properties: ExtensionProperty::new(),
            };

            let template_train = TemplateTrain {
                id: template_train_id,
                name: format!("テンプレート{}", i),
                train_type_id,
                start_station,
                segments: Vec::new(),
                properties: ExtensionProperty::new(),
            };

            template_train_ids.push(template_train_id);
            assert!(root.add_template_train(template_train).is_ok());
        }

        assert_eq!(root.template_trains.len(), 3);

        for template_train_id in template_train_ids {
            assert!(root.delete_template_train(template_train_id).is_ok());
        }

        assert_eq!(root.template_trains.len(), 0);
    }

    /// StopType が正しく設定・変更されることをテスト
    #[test]
    fn test_stop_type_variations() {
        let stop_time = Time::new(0, 0, 30);
        let stop_type_stop = StopType::Stop(stop_time);
        assert_eq!(stop_type_stop, StopType::Stop(stop_time));

        let stop_type_pass = StopType::Pass;
        assert_eq!(stop_type_pass, StopType::Pass);

        assert_ne!(stop_type_stop, stop_type_pass);
    }

    /// TemplateTrainStation の生成が正しく行われることをテスト
    #[test]
    fn test_template_train_station_creation() {
        let station_id = StationId::new(WeaverailId::new(1));
        let track_id = TrackId::new(WeaverailId::new(1));

        let station = TemplateTrainStation {
            id: TemplateTrainStationId::new(WeaverailId::new(1)),
            station_id,
            track_id,
            stop_time: StopType::Stop(Time::new(0, 0, 30)),
            properties: ExtensionProperty::new(),
        };

        assert_eq!(station.station_id, station_id);
        assert_eq!(station.track_id, track_id);
        assert_eq!(station.stop_time, StopType::Stop(Time::new(0, 0, 30)));
    }
}
