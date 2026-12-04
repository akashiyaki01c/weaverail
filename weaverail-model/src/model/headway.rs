//! 列車の運転時隔（ダイヤ上の最小間隔）を表すデータ構造を定義するモジュール。
//!
//! 時隔は次の 3 段階で解決される（Cascade）。
//!
//! 1. 駅ごとの固有値 ([`HeadwayRule`])
//! 2. 駅ごとの既定値 ([`HeadwaySettings::station_defaults`])
//! 3. 時刻表全体の既定値 ([`HeadwaySettings::defaults`])
//!
//! 固有値は条件（種別・停車/通過・進入/進出駅間・番線）を指定でき、
//! より多くの条件を指定したルールほど優先される。

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::model::{line_segment::LineSegmentId, station::StationId, time::Time, track::TrackId};

/// 時隔の種別。
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Debug,
    Serialize,
    Deserialize,
)]
pub enum HeadwayKind {
    /// 着々時隔 / 着通時隔 / 通着時隔（別番線の到着同士）
    ArrivalArrival,
    /// 発々時隔 / 発通時隔 / 通発時隔（別番線の出発同士）
    DepartureDeparture,
    /// 着発時隔 / 着通時隔 / 通発時隔 / 通通時隔（同一番線の出発→到着）
    ArrivalDeparture,
    /// 折り返し時隔（同一番線の折り返し）
    Turnaround,
    /// 単線時隔（単線区間で上下列車が衝突しないための時隔）
    SingleTrack,
}

/// 前列車・次列車の停車（停車）と通過（通）の組み合わせ。
///
/// - 到着系: 着々 / 着通 / 通着（通通は対象外）
/// - 出発系: 発々 / 発通 / 通発（通通は対象外）
/// - 同一番線: 着発 / 着通 / 通発 / 通通
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Debug,
    Serialize,
    Deserialize,
)]
pub enum StopPattern {
    /// 前列車も次列車も停車する。
    StopStop,
    /// 前列車が停車し、次列車が通過する。
    StopPass,
    /// 前列車が通過し、次列車が停車する。
    PassStop,
    /// 前列車も次列車も通過する。
    PassPass,
}

impl StopPattern {
    /// 前列車・次列車の停車有無から組み合わせを作る。
    pub const fn from_flags(preceding_stops: bool, following_stops: bool) -> Self {
        match (preceding_stops, following_stops) {
            (true, true) => Self::StopStop,
            (true, false) => Self::StopPass,
            (false, true) => Self::PassStop,
            (false, false) => Self::PassPass,
        }
    }
}

impl Default for StopPattern {
    fn default() -> Self {
        Self::StopStop
    }
}

/// 別番線の到着同士（着々 / 着通 / 通着）の時隔。
///
/// 通通（双方通過）は仕様上対象外のため値を持たない。
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Serialize,
    Deserialize,
)]
pub struct ArrivalArrivalHeadway {
    /// 着々時隔
    pub stop_stop: Time,
    /// 着通時隔
    pub stop_pass: Time,
    /// 通着時隔
    pub pass_stop: Time,
}

impl Default for ArrivalArrivalHeadway {
    fn default() -> Self {
        Self {
            stop_stop: default_headway(),
            stop_pass: default_headway(),
            pass_stop: default_headway(),
        }
    }
}

impl ArrivalArrivalHeadway {
    /// 停車パターンに対応する時隔を返す。通通は対象外。
    pub fn get(&self, pattern: StopPattern) -> Option<Time> {
        match pattern {
            StopPattern::StopStop => Some(self.stop_stop),
            StopPattern::StopPass => Some(self.stop_pass),
            StopPattern::PassStop => Some(self.pass_stop),
            StopPattern::PassPass => None,
        }
    }
}

/// 別番線の出発同士（発々 / 発通 / 通発）の時隔。
///
/// 通通（双方通過）は仕様上対象外のため値を持たない。
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Serialize,
    Deserialize,
)]
pub struct DepartureDepartureHeadway {
    /// 発々時隔
    pub stop_stop: Time,
    /// 発通時隔
    pub stop_pass: Time,
    /// 通発時隔
    pub pass_stop: Time,
}

impl Default for DepartureDepartureHeadway {
    fn default() -> Self {
        Self {
            stop_stop: default_headway(),
            stop_pass: default_headway(),
            pass_stop: default_headway(),
        }
    }
}

impl DepartureDepartureHeadway {
    /// 停車パターンに対応する時隔を返す。通通は対象外。
    pub fn get(&self, pattern: StopPattern) -> Option<Time> {
        match pattern {
            StopPattern::StopStop => Some(self.stop_stop),
            StopPattern::StopPass => Some(self.stop_pass),
            StopPattern::PassStop => Some(self.pass_stop),
            StopPattern::PassPass => None,
        }
    }
}

/// 同一番線の出発→到着（着発 / 着通 / 通発 / 通通）の時隔。
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Serialize,
    Deserialize,
)]
pub struct ArrivalDepartureHeadway {
    /// 着発時隔
    pub stop_stop: Time,
    /// 着通時隔
    pub stop_pass: Time,
    /// 通発時隔
    pub pass_stop: Time,
    /// 通通時隔
    pub pass_pass: Time,
}

impl Default for ArrivalDepartureHeadway {
    fn default() -> Self {
        Self {
            stop_stop: default_headway(),
            stop_pass: default_headway(),
            pass_stop: default_headway(),
            pass_pass: default_headway(),
        }
    }
}

impl ArrivalDepartureHeadway {
    /// 停車パターンに対応する時隔を返す。
    pub fn get(&self, pattern: StopPattern) -> Time {
        match pattern {
            StopPattern::StopStop => self.stop_stop,
            StopPattern::StopPass => self.stop_pass,
            StopPattern::PassStop => self.pass_stop,
            StopPattern::PassPass => self.pass_pass,
        }
    }
}

/// 3 段階 Cascade の各段で利用する時隔値の集合。
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Serialize,
    Deserialize,
)]
pub struct HeadwayValues {
    /// 別番線の到着同士
    pub arrival_arrival: ArrivalArrivalHeadway,
    /// 別番線の出発同士
    pub departure_departure: DepartureDepartureHeadway,
    /// 同一番線の出発→到着
    pub arrival_departure: ArrivalDepartureHeadway,
    /// 折り返し時隔（今回のグラフ生成では保留）
    pub turnaround: Time,
    /// 単線時隔（今回のグラフ生成では保留）
    pub single_track: Time,
}

impl Default for HeadwayValues {
    fn default() -> Self {
        Self {
            arrival_arrival: ArrivalArrivalHeadway::default(),
            departure_departure: DepartureDepartureHeadway::default(),
            arrival_departure: ArrivalDepartureHeadway::default(),
            turnaround: default_headway(),
            single_track: default_headway(),
        }
    }
}

impl HeadwayValues {
    /// 指定した種別・停車パターンに対応する時隔を返す。
    pub fn get(&self, kind: HeadwayKind, pattern: StopPattern) -> Option<Time> {
        match kind {
            HeadwayKind::ArrivalArrival => self.arrival_arrival.get(pattern),
            HeadwayKind::DepartureDeparture => self.departure_departure.get(pattern),
            HeadwayKind::ArrivalDeparture => Some(self.arrival_departure.get(pattern)),
            HeadwayKind::Turnaround => Some(self.turnaround),
            HeadwayKind::SingleTrack => Some(self.single_track),
        }
    }
}

/// 時隔を解決するための条件。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct HeadwayCondition {
    /// 時隔の種別
    pub kind: HeadwayKind,
    /// 停車パターン
    pub stop_pattern: StopPattern,
    /// 前列車が進入する駅間（到着系）または進出する駅間（出発系）
    pub preceding_segment_id: Option<LineSegmentId>,
    /// 次列車が進入する駅間（到着系）または進出する駅間（出発系）
    pub following_segment_id: Option<LineSegmentId>,
    /// 前列車の番線
    pub preceding_track_id: Option<TrackId>,
    /// 次列車の番線
    pub following_track_id: Option<TrackId>,
}

impl Default for HeadwayKind {
    fn default() -> Self {
        Self::ArrivalArrival
    }
}

/// 駅ごとの固有時隔。
///
/// `None` の条件はワイルドカードとして扱う。
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Serialize,
    Deserialize,
)]
pub struct HeadwayRule {
    /// 時隔の種別
    pub kind: HeadwayKind,
    /// 停車パターン（`None` はすべてのパターン）
    pub stop_pattern: Option<StopPattern>,
    /// 前列車の駅間（`None` はすべての駅間）
    pub preceding_segment_id: Option<LineSegmentId>,
    /// 次列車の駅間（`None` はすべての駅間）
    pub following_segment_id: Option<LineSegmentId>,
    /// 前列車の番線（`None` はすべての番線）
    pub preceding_track_id: Option<TrackId>,
    /// 次列車の番線（`None` はすべての番線）
    pub following_track_id: Option<TrackId>,
    /// 時隔値
    pub interval: Time,
}

impl HeadwayRule {
    /// 条件に一致するか。
    pub fn matches(&self, condition: &HeadwayCondition) -> bool {
        self.kind == condition.kind
            && self
                .stop_pattern
                .is_none_or(|pattern| pattern == condition.stop_pattern)
            && self
                .preceding_segment_id
                .is_none_or(|segment| Some(segment) == condition.preceding_segment_id)
            && self
                .following_segment_id
                .is_none_or(|segment| Some(segment) == condition.following_segment_id)
            && self
                .preceding_track_id
                .is_none_or(|track| Some(track) == condition.preceding_track_id)
            && self
                .following_track_id
                .is_none_or(|track| Some(track) == condition.following_track_id)
    }

    /// 条件の具体性。指定された条件が多いほど大きくなる。
    pub fn specificity(&self) -> usize {
        usize::from(self.stop_pattern.is_some())
            + usize::from(self.preceding_segment_id.is_some())
            + usize::from(self.following_segment_id.is_some())
            + usize::from(self.preceding_track_id.is_some())
            + usize::from(self.following_track_id.is_some())
    }
}

impl Default for HeadwayRule {
    fn default() -> Self {
        Self {
            kind: HeadwayKind::ArrivalArrival,
            stop_pattern: None,
            preceding_segment_id: None,
            following_segment_id: None,
            preceding_track_id: None,
            following_track_id: None,
            interval: default_headway(),
        }
    }
}

/// プロジェクト全体の時隔設定。
#[derive(
    weaverail_object::DnaObjectable,
    weaverail_object::RnaObjectable,
    ts_rs::TS,
    Clone,
    PartialEq,
    Debug,
    Serialize,
    Deserialize,
)]
pub struct HeadwaySettings {
    /// プロジェクト全体の既定値（Cascade の最下段）
    pub defaults: HeadwayValues,
    /// 駅ごとの既定値（Cascade の中段）
    pub station_defaults: IndexMap<StationId, HeadwayValues>,
    /// 駅ごとの固有値（Cascade の最上段）
    pub station_rules: IndexMap<StationId, Vec<HeadwayRule>>,
}

impl Default for HeadwaySettings {
    fn default() -> Self {
        Self {
            defaults: HeadwayValues::default(),
            station_defaults: IndexMap::new(),
            station_rules: IndexMap::new(),
        }
    }
}

impl HeadwaySettings {
    /// 駅ごとの固有値・駅既定値・全体既定値の順に時隔を解決する。
    ///
    /// 固有値が複数一致する場合は、条件の具体性が最も高いものを採用する。
    /// 具体性が同じ場合は後から追加されたものを優先する。
    pub fn resolve(&self, station_id: StationId, condition: &HeadwayCondition) -> Option<Time> {
        if let Some(rules) = self.station_rules.get(&station_id)
            && let Some(rule) = rules
                .iter()
                .filter(|rule| rule.matches(condition))
                .max_by_key(|rule| rule.specificity())
        {
            return Some(rule.interval);
        }

        if let Some(values) = self.station_defaults.get(&station_id)
            && let Some(interval) = values.get(condition.kind, condition.stop_pattern)
        {
            return Some(interval);
        }

        self.defaults.get(condition.kind, condition.stop_pattern)
    }

    /// 駅ごとの既定値を設定する。
    pub fn set_station_defaults(&mut self, station_id: StationId, values: HeadwayValues) {
        self.station_defaults.insert(station_id, values);
    }

    /// 駅ごとの既定値を削除する。
    pub fn remove_station_defaults(&mut self, station_id: StationId) -> Option<HeadwayValues> {
        self.station_defaults.shift_remove(&station_id)
    }

    /// 駅ごとの固有値を追加する。
    ///
    /// 同じ条件のルールが既にある場合は置き換える。
    pub fn set_rule(&mut self, station_id: StationId, rule: HeadwayRule) {
        let rules = self.station_rules.entry(station_id).or_default();
        let same_condition = |existing: &HeadwayRule| {
            existing.kind == rule.kind
                && existing.stop_pattern == rule.stop_pattern
                && existing.preceding_segment_id == rule.preceding_segment_id
                && existing.following_segment_id == rule.following_segment_id
                && existing.preceding_track_id == rule.preceding_track_id
                && existing.following_track_id == rule.following_track_id
        };
        if let Some(existing) = rules.iter_mut().find(|existing| same_condition(existing)) {
            *existing = rule;
        } else {
            rules.push(rule);
        }
    }

    /// 駅ごとの固有値を削除する。
    pub fn remove_rules(&mut self, station_id: StationId) -> Option<Vec<HeadwayRule>> {
        self.station_rules.shift_remove(&station_id)
    }
}

/// 従来互換のための既定時隔（2 分）。
pub const fn default_headway() -> Time {
    Time::new(0, 2, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::id::WeaverailId;

    fn station_id(value: u32) -> StationId {
        StationId::new(WeaverailId::new(value))
    }

    fn segment_id(value: u32) -> LineSegmentId {
        LineSegmentId::new(WeaverailId::new(value))
    }

    fn track_id(value: u32) -> TrackId {
        TrackId::new(WeaverailId::new(value))
    }

    fn condition(kind: HeadwayKind, pattern: StopPattern) -> HeadwayCondition {
        HeadwayCondition {
            kind,
            stop_pattern: pattern,
            preceding_segment_id: Some(segment_id(10)),
            following_segment_id: Some(segment_id(10)),
            preceding_track_id: Some(track_id(20)),
            following_track_id: Some(track_id(21)),
        }
    }

    #[test]
    fn default_headway_is_two_minutes() {
        let settings = HeadwaySettings::default();
        for kind in [
            HeadwayKind::ArrivalArrival,
            HeadwayKind::DepartureDeparture,
            HeadwayKind::ArrivalDeparture,
            HeadwayKind::Turnaround,
            HeadwayKind::SingleTrack,
        ] {
            for pattern in [
                StopPattern::StopStop,
                StopPattern::StopPass,
                StopPattern::PassStop,
                StopPattern::PassPass,
            ] {
                let resolved = settings.resolve(station_id(1), &condition(kind, pattern));
                if matches!(
                    (kind, pattern),
                    (
                        HeadwayKind::ArrivalArrival | HeadwayKind::DepartureDeparture,
                        StopPattern::PassPass
                    )
                ) {
                    assert_eq!(resolved, None);
                } else {
                    assert_eq!(resolved, Some(Time::new(0, 2, 0)));
                }
            }
        }
    }

    #[test]
    fn station_default_overrides_global_default() {
        let station = station_id(1);
        let mut settings = HeadwaySettings::default();
        let mut values = HeadwayValues::default();
        values.arrival_arrival.stop_stop = Time::new(0, 3, 0);
        settings.set_station_defaults(station, values);

        assert_eq!(
            settings.resolve(
                station,
                &condition(HeadwayKind::ArrivalArrival, StopPattern::StopStop)
            ),
            Some(Time::new(0, 3, 0))
        );
        assert_eq!(
            settings.resolve(
                station_id(2),
                &condition(HeadwayKind::ArrivalArrival, StopPattern::StopStop)
            ),
            Some(Time::new(0, 2, 0))
        );
    }

    #[test]
    fn specific_rule_overrides_station_default() {
        let station = station_id(1);
        let mut settings = HeadwaySettings::default();
        let mut values = HeadwayValues::default();
        values.arrival_arrival.stop_stop = Time::new(0, 3, 0);
        values.arrival_arrival.stop_pass = Time::new(0, 3, 0);
        settings.set_station_defaults(station, values);
        settings.set_rule(
            station,
            HeadwayRule {
                kind: HeadwayKind::ArrivalArrival,
                stop_pattern: Some(StopPattern::StopStop),
                preceding_segment_id: Some(segment_id(10)),
                following_segment_id: Some(segment_id(10)),
                preceding_track_id: Some(track_id(20)),
                following_track_id: Some(track_id(21)),
                interval: Time::new(0, 4, 0),
            },
        );

        assert_eq!(
            settings.resolve(
                station,
                &condition(HeadwayKind::ArrivalArrival, StopPattern::StopStop)
            ),
            Some(Time::new(0, 4, 0))
        );
        assert_eq!(
            settings.resolve(
                station,
                &condition(HeadwayKind::ArrivalArrival, StopPattern::StopPass)
            ),
            Some(Time::new(0, 3, 0))
        );
    }

    #[test]
    fn more_specific_rule_wins() {
        let station = station_id(1);
        let mut settings = HeadwaySettings::default();
        settings.set_rule(
            station,
            HeadwayRule {
                kind: HeadwayKind::DepartureDeparture,
                stop_pattern: None,
                preceding_segment_id: None,
                following_segment_id: None,
                preceding_track_id: None,
                following_track_id: None,
                interval: Time::new(0, 3, 0),
            },
        );
        settings.set_rule(
            station,
            HeadwayRule {
                kind: HeadwayKind::DepartureDeparture,
                stop_pattern: Some(StopPattern::StopStop),
                preceding_segment_id: Some(segment_id(10)),
                following_segment_id: None,
                preceding_track_id: None,
                following_track_id: None,
                interval: Time::new(0, 4, 0),
            },
        );

        assert_eq!(
            settings.resolve(
                station,
                &condition(HeadwayKind::DepartureDeparture, StopPattern::StopStop)
            ),
            Some(Time::new(0, 4, 0))
        );
        assert_eq!(
            settings.resolve(
                station,
                &condition(HeadwayKind::DepartureDeparture, StopPattern::StopPass)
            ),
            Some(Time::new(0, 3, 0))
        );
    }

    #[test]
    fn set_rule_replaces_same_condition() {
        let station = station_id(1);
        let mut settings = HeadwaySettings::default();
        let rule = HeadwayRule {
            kind: HeadwayKind::ArrivalDeparture,
            stop_pattern: Some(StopPattern::StopStop),
            preceding_segment_id: Some(segment_id(10)),
            following_segment_id: Some(segment_id(11)),
            preceding_track_id: Some(track_id(20)),
            following_track_id: Some(track_id(20)),
            interval: Time::new(0, 1, 0),
        };
        settings.set_rule(station, rule.clone());
        settings.set_rule(
            station,
            HeadwayRule {
                interval: Time::new(0, 2, 30),
                ..rule
            },
        );

        let rules = settings.station_rules.get(&station).unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].interval, Time::new(0, 2, 30));
    }

    #[test]
    fn stop_pattern_from_flags() {
        assert_eq!(StopPattern::from_flags(true, true), StopPattern::StopStop);
        assert_eq!(StopPattern::from_flags(true, false), StopPattern::StopPass);
        assert_eq!(StopPattern::from_flags(false, true), StopPattern::PassStop);
        assert_eq!(StopPattern::from_flags(false, false), StopPattern::PassPass);
    }
}
