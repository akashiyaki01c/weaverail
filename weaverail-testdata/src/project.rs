/// テストデータを取得するクレート群
use weaverail_model::{
    model::{
        ExtensionProperty,
        diagram_view_settings::{DiagramViewSegment, DiagramViewSettings, DiagramViewSettingsId},
        headway::{
            ArrivalArrivalHeadway, ArrivalDepartureHeadway, DepartureDepartureHeadway, HeadwayKind,
            HeadwayRule, HeadwayValues, StopPattern,
        },
        line::{Line, LineId, SegmentRef},
        line_segment::{LineSegment, LineSegmentId},
        segment_train_order::SegmentTrainOrder,
        station::{Station, StationId},
        template_train::{
            StopType, TemplateTrain, TemplateTrainId, TemplateTrainSection, TemplateTrainSegment,
            TemplateTrainSegmentId, TemplateTrainStation, TemplateTrainStationId,
        },
        time::Time,
        timetable::{SegmentTrainOrders, Timetable, TimetableId},
        track::{Track, TrackId},
        train::{TemplateSegment, Train, TrainId},
        train_type::{TrainType, TrainTypeId},
    },
    path::Heddle,
    project::WeaverailProject,
};
use weaverail_operation::command::{
    Command, CommandManager, EmptyEventEmitter,
    line::AddLineCommand,
    segment::{AddSegmentCommand, PushBackSegmentCommand},
    station::AddStationCommand,
    track::AddTrackCommand,
    train_type::AddTrainTypeCommand,
};

fn remove_brackets(mut s: &str) -> &str {
    s = s.split("\t").collect::<Vec<&str>>()[0];
    if s.starts_with('(') && s.ends_with(')') {
        s.strip_prefix('(').unwrap().strip_suffix(')').unwrap()
    } else {
        s
    }
}

fn add_stations(manager: &mut CommandManager) {
    let station = include_str!("./station.csv");
    for sta_name in station.split("\n") {
        if sta_name.is_empty() {
            continue;
        }
        if sta_name == "駅名" {
            continue;
        }
        if sta_name.starts_with("(") {
            continue;
        }
        if sta_name.starts_with("#") {
            continue;
        }

        if sta_name.contains("\t") {
            let cell: Vec<&str> = sta_name.split("\t").collect();
            let station = Station::new(StationId::new(manager.project.id_issuer.next()), cell[0]);
            let _ = manager.execute(Box::new(AddStationCommand::new(station.clone())));
            for track_name in cell[1].split(",") {
                let track = Track::new(
                    TrackId::new(manager.project.id_issuer.next()),
                    station.id,
                    track_name,
                );
                let _ = manager.execute(Box::new(AddTrackCommand::new(track)));
            }
        } else {
            let id = manager.project.id_issuer.next();
            let _ = manager.execute(Box::new(AddStationCommand::new(Station::new(
                StationId::new(id),
                sta_name,
            ))));
        }
    }
}

fn add_new_stations(manager: &mut CommandManager) {
    let station = include_str!("./station-new.csv");
    for row in station.split("\n") {
        let cell: Vec<&str> = row.split("\t").collect();
        let station_code = cell[0]; // 駅ID
        let station_name = cell[1]; // 駅名(漢字)
        let station_type = cell[2]; // 駅格
        let station_name_short = cell[3]; // 略称
        let station_name_hira = cell[4]; // 駅名(ひらがな)
        let station_name_kata = cell[5]; // 駅名(カタカナ)
        let station_name_roma = cell[6]; // 駅名(ローマ字)
        let station_name_zh1 = cell[7]; // 駅名(簡体字)
        let station_name_zh2 = cell[8]; // 駅名(繁体字)
        let station_name_ko = cell[9]; // 駅名(韓国語)
        let address = cell[10]; // 住所
        let station_number = cell[11]; // 駅番号
        let jisha = cell[12]; // 自社
        let track_list = cell[14]; // 線路数

        let mut station = Station::new(
            StationId::new(manager.project.id_issuer.next()),
            station_name,
        );
        station
            .properties
            .set("code", Heddle::String(station_code.to_string()));
        station
            .properties
            .set("type", Heddle::String(station_type.to_string()));
        station
            .properties
            .set("name_short", Heddle::String(station_name_short.to_string()));
        station
            .properties
            .set("name_hira", Heddle::String(station_name_hira.to_string()));
        station
            .properties
            .set("name_kata", Heddle::String(station_name_kata.to_string()));
        station
            .properties
            .set("name_roma", Heddle::String(station_name_roma.to_string()));
        station
            .properties
            .set("name_zh1", Heddle::String(station_name_zh1.to_string()));
        station
            .properties
            .set("name_zh2", Heddle::String(station_name_zh2.to_string()));
        station
            .properties
            .set("name_ko", Heddle::String(station_name_ko.to_string()));
        station
            .properties
            .set("address", Heddle::String(address.to_string()));
        station
            .properties
            .set("number", Heddle::String(station_number.to_string()));
        station
            .properties
            .set("jisha", Heddle::Boolean(jisha == "TRUE"));

        let _ = manager.execute(Box::new(AddStationCommand::new(station.clone())));
        for track_name in track_list.split(",") {
            let track = Track::new(
                TrackId::new(manager.project.id_issuer.next()),
                station.id,
                track_name,
            );
            let _ = manager.execute(Box::new(AddTrackCommand::new(track)));
        }
    }
}

fn add_lines(manager: &mut CommandManager) {
    let station = include_str!("./station.csv");
    for line_str in station.split("\n\n") {
        let id = LineId::new(manager.project.id_issuer.next());
        let mut line = Line::new(id, "", &[]);
        let mut commands: Vec<Box<dyn Command>> = Vec::new();
        let mut before_name = "".to_string();
        for sta_name in line_str.split("\n") {
            if sta_name.is_empty() {
                continue;
            }
            if sta_name.starts_with("#") {
                line.name = sta_name.replace("#", "").to_string();
                continue;
            }
            let sta_name = remove_brackets(sta_name);

            if before_name.is_empty() {
                before_name = sta_name.to_string();
                continue;
            }

            let id = manager.project.id_issuer.next();
            let before_station = manager
                .project
                .railway
                .find_station_by_name(&before_name)
                .unwrap();
            let current_station = manager
                .project
                .railway
                .find_station_by_name(sta_name)
                .unwrap();
            let segment = LineSegment::new(
                LineSegmentId::new(id),
                before_station.id,
                current_station.id,
            );
            commands.push(Box::new(AddSegmentCommand::new(segment.clone())));
            commands.push(Box::new(PushBackSegmentCommand::new(
                line.id, segment.id, false,
            )));
            before_name = sta_name.to_string();
        }
        let _ = manager.execute(Box::new(AddLineCommand::new(line)));
        for command in commands {
            let _ = manager.execute(command);
        }
    }
}

#[derive(Clone, Copy)]
enum TrackDirection {
    Down,
    Up,
}

impl TrackDirection {
    fn preferred_track_names(self) -> &'static [&'static str] {
        match self {
            Self::Down => &["1番線", "下り線"],
            Self::Up => &["1番線", "上り線"],
        }
    }
}

fn find_template_track_id(
    manager: &mut CommandManager,
    station_id: StationId,
    direction: TrackDirection,
) -> TrackId {
    for track_name in direction.preferred_track_names() {
        if let Some(track_id) = manager
            .project
            .railway
            .tracks
            .values()
            .find(|track| track.station_id == station_id && track.name == *track_name)
            .map(|track| track.id)
        {
            return track_id;
        }
    }
    if let Some(track_id) = manager
        .project
        .railway
        .tracks
        .values()
        .find(|track| track.station_id == station_id)
        .map(|track| track.id)
    {
        return track_id;
    }

    // 番線情報を持たない駅には、進行方向の先頭候補（通常は 1番線）を追加する。
    let track = Track::new(
        TrackId::new(manager.project.id_issuer.next()),
        station_id,
        direction.preferred_track_names()[0],
    );
    let _ = manager.execute(Box::new(AddTrackCommand::new(track.clone())));
    track.id
}

fn parse_template_stop_type(cell: &str, station_name: &str) -> StopType {
    match cell {
        "発" | "着" => StopType::Stop(Time::new(0, 0, 0)),
        "↓" => StopType::Pass,
        seconds => StopType::Stop(Time::new(
            0,
            0,
            seconds
                .parse::<u32>()
                .unwrap_or_else(|_| panic!("停車時分を解釈できません: {station_name}: {seconds}")),
        )),
    }
}

/// 列車パターン形式の TSV を読み込み、テンプレート列車を登録する。
///
/// 1 行目は列車ごとの 5 列ブロック、2 行目は駅名と列見出し、3 行目以降は
/// 駅ごとのデータである。
fn add_template_trains(
    manager: &mut CommandManager,
    line_name: &str,
    direction: TrackDirection,
    input: &str,
) {
    let mut lines = input.lines();
    let header_cells: Vec<&str> = lines
        .next()
        .expect("テンプレート列車 TSV のヘッダがありません")
        .split('\t')
        .collect();
    assert_eq!(
        (header_cells.len() - 1) % 5,
        0,
        "テンプレート列車 TSV の列数が不正です"
    );
    let train_count = (header_cells.len() - 1) / 5;

    let station_rows: Vec<Vec<&str>> = lines
        .filter(|line| !line.is_empty())
        .map(|line| line.split('\t').collect())
        .filter(|cells: &Vec<&str>| cells.first().is_some_and(|cell| *cell != "駅名"))
        .collect();

    for train_index in 0..train_count {
        let offset = 1 + train_index * 5;
        let train_type_name = header_cells[offset];
        let variant_name = header_cells[offset + 1];
        if train_type_name.is_empty() {
            continue;
        }

        let train_type = manager
            .project
            .railway
            .find_train_type_by_name(train_type_name)
            .unwrap_or_else(|| panic!("列車種別が見つかりません: {train_type_name}"));
        let train_type_id = train_type.id;
        let train_type_name = train_type.name.clone();

        let mut start_station = TemplateTrainStation::default();
        let mut start_station_name: Option<String> = None;
        let mut end_station_name: Option<String> = None;
        let mut previous_station_name: Option<String> = None;
        let mut segments = Vec::new();

        for cells in &station_rows {
            let Some(block) = cells.get(offset..offset + 5) else {
                continue;
            };
            let stop_cell = block[0];
            if stop_cell.is_empty() {
                continue;
            }
            let station_name = cells[0];
            let stop_time = parse_template_stop_type(stop_cell, station_name);
            let station = manager
                .project
                .railway
                .find_station_by_name(station_name)
                .unwrap_or_else(|| panic!("駅が見つかりません: {station_name}"));
            let station_id = station.id;
            let track_id = find_template_track_id(manager, station_id, direction);

            match &previous_station_name {
                None => {
                    start_station = TemplateTrainStation {
                        id: TemplateTrainStationId::new(manager.project.id_issuer.next()),
                        station_id,
                        track_id,
                        stop_time: StopType::Stop(Time::new(0, 0, 0)),
                        properties: ExtensionProperty::new(),
                    };
                    start_station_name = Some(station_name.to_string());
                }
                Some(previous_name) => {
                    let running_time = block[2].parse::<u32>().unwrap_or_else(|_| {
                        panic!(
                            "運転時秒を解釈できません: {previous_name}→{station_name}: {}",
                            block[2]
                        )
                    });
                    let segment_ref = manager
                        .project
                        .railway
                        .find_segment_by_name(previous_name, station_name)
                        .unwrap_or_else(|_| {
                            panic!("駅間が見つかりません: {previous_name}→{station_name}")
                        });
                    let segment_id = segment_ref.segment_id;
                    let is_reversed = segment_ref.is_reversed;
                    let template_segment_id =
                        TemplateTrainSegmentId::new(manager.project.id_issuer.next());
                    let template_station_id =
                        TemplateTrainStationId::new(manager.project.id_issuer.next());
                    segments.push(TemplateTrainSection {
                        segment: TemplateTrainSegment {
                            id: template_segment_id,
                            segment_id,
                            is_reversed,
                            running_time: Time::new_from_total_second(running_time),
                            properties: ExtensionProperty::new(),
                        },
                        station: TemplateTrainStation {
                            id: template_station_id,
                            station_id,
                            track_id,
                            stop_time,
                            properties: ExtensionProperty::new(),
                        },
                    });
                    end_station_name = Some(station_name.to_string());
                }
            }
            previous_station_name = Some(station_name.to_string());
        }

        let Some(start_station_name) = start_station_name else {
            continue;
        };
        let end_station_name = end_station_name.unwrap_or_else(|| start_station_name.clone());
        let template_train = TemplateTrain {
            id: TemplateTrainId::new(manager.project.id_issuer.next()),
            name: format!(
                "{line_name}-{train_type_name}-{variant_name}-{start_station_name}→{end_station_name}"
            ),
            train_type_id,
            start_station,
            segments,
            properties: ExtensionProperty::new(),
        };
        manager
            .project
            .railway
            .template_trains
            .insert(template_train.id, template_train);
    }
}

#[allow(dead_code)]
fn add_template_trains_from_matrix(
    manager: &mut CommandManager,
    direction: TrackDirection,
    input: &str,
) {
    let prefix = input.split("\t").next().unwrap();
    let train_type_name: Vec<&str> = input
        .split("\n")
        .next()
        .unwrap()
        .split("\t")
        .skip(2)
        .collect();
    for train_type_index in 0..train_type_name.len() {
        let template_id = TemplateTrainId::new(manager.project.id_issuer.next());
        let train_type = manager
            .project
            .railway
            .find_train_type_by_name(train_type_name.get(train_type_index).unwrap())
            .unwrap_or_else(|| panic!("{:?}", train_type_name.get(train_type_index)));
        let mut template_train = TemplateTrain {
            id: template_id,
            name: format!("{}-{}", prefix, train_type.name),
            train_type_id: train_type.id,
            start_station: TemplateTrainStation::default(),
            segments: Vec::new(),
            properties: ExtensionProperty::new(),
        };
        for row in input.split("\n").skip(1) {
            let cells: Vec<&str> = row.split("\t").collect();
            let station_between_name = cells.first().unwrap();
            let start_station_name = station_between_name
                .split("→")
                .collect::<Vec<&str>>()
                .first()
                .unwrap()
                .to_string();
            let start_station = manager
                .project
                .railway
                .find_station_by_name(&start_station_name)
                .unwrap();
            let end_station_name = station_between_name
                .split("→")
                .collect::<Vec<&str>>()
                .get(1)
                .unwrap()
                .to_string();
            let end_station = manager
                .project
                .railway
                .find_station_by_name(&end_station_name)
                .unwrap();
            let end_station_id = end_station.id;
            let stop_time = str::parse(cells.get(1).unwrap()).unwrap();
            let is_passing = cells.get(2 + train_type_index).unwrap().ends_with("p");
            let running_time =
                str::parse(&cells.get(2 + train_type_index).unwrap().replace("p", "")).unwrap();

            if template_train.segments.is_empty() {
                let start_station_id = start_station.id;
                let start_station_track_id =
                    find_template_track_id(manager, start_station_id, direction);
                template_train.start_station = TemplateTrainStation {
                    id: TemplateTrainStationId::new(manager.project.id_issuer.next()),
                    station_id: start_station_id,
                    track_id: start_station_track_id,
                    stop_time: StopType::Stop(Time::new(0, 0, 0)),
                    properties: ExtensionProperty::new(),
                }
            }
            let segment_id = manager.project.id_issuer.next();
            let station_id = manager.project.id_issuer.next();
            let seg_ref = manager
                .project
                .railway
                .find_segment_by_name(&start_station_name, &end_station_name)
                .unwrap();
            let segment = seg_ref.segment_id;
            let is_reversed = seg_ref.is_reversed;
            let end_station_track_id = find_template_track_id(manager, end_station_id, direction);
            template_train.segments.push(TemplateTrainSection {
                segment: TemplateTrainSegment {
                    id: TemplateTrainSegmentId::new(segment_id),
                    segment_id: segment,
                    running_time: Time::new_from_total_second(running_time),
                    is_reversed,
                    properties: ExtensionProperty::new(),
                },
                station: TemplateTrainStation {
                    id: TemplateTrainStationId::new(station_id),
                    station_id: end_station_id,
                    track_id: end_station_track_id,
                    stop_time: if is_passing {
                        StopType::Pass
                    } else {
                        StopType::Stop(Time::new(0, 0, stop_time))
                    },
                    properties: ExtensionProperty::new(),
                },
            });
        }

        // 暫定処置始まり
        manager
            .project
            .railway
            .template_trains
            .insert(template_train.id, template_train);
        // 暫定処置終わり
    }
}

fn add_train_types(manager: &mut CommandManager) {
    let train_types = include_str!("./traintype.csv");
    for train_type in train_types.split("\n") {
        let id = manager.project.id_issuer.next();
        let _ = manager.execute(Box::new(AddTrainTypeCommand::new(TrainType::new(
            TrainTypeId::new(id),
            train_type,
        ))));
    }
}

fn add_test_train(manager: &mut CommandManager, is_detail: bool) {
    let mut timetable = Timetable::new(TimetableId::new(manager.project.id_issuer.next()), "1号表");

    // 12:00発湊川発姫路行特急
    let mut train_ltd1 = Train::new(TrainId::new(manager.project.id_issuer.next()), timetable.id);
    train_ltd1.start_departure_time = Time::new(12, 0, 0);
    train_ltd1.template_segments.push(TemplateSegment {
        template_train_id: manager
            .project
            .railway
            .find_template_train_by_name("神姫線下り-特急-基本Ｐ-湊川→姫路")
            .unwrap()
            .id,
        start_station_id: manager
            .project
            .railway
            .find_station_by_name("湊川")
            .unwrap()
            .id,
        end_station_id: manager
            .project
            .railway
            .find_station_by_name("姫路")
            .unwrap()
            .id,
    });
    manager
        .project
        .railway
        .trains
        .insert(train_ltd1.id, train_ltd1.clone());

    // 12:10発湊川発姫路行特急
    let mut train_ltd2 = Train::new(TrainId::new(manager.project.id_issuer.next()), timetable.id);
    train_ltd2.start_departure_time = Time::new(12, 10, 0);
    train_ltd2.template_segments.push(TemplateSegment {
        template_train_id: manager
            .project
            .railway
            .find_template_train_by_name("神姫線下り-特急-基本Ｐ-湊川→姫路")
            .unwrap()
            .id,
        start_station_id: manager
            .project
            .railway
            .find_station_by_name("湊川")
            .unwrap()
            .id,
        end_station_id: manager
            .project
            .railway
            .find_station_by_name("姫路")
            .unwrap()
            .id,
    });
    manager
        .project
        .railway
        .trains
        .insert(train_ltd2.id, train_ltd2.clone());

    // 12:20発湊川発姫路行急行
    let mut train_ltd3 = Train::new(TrainId::new(manager.project.id_issuer.next()), timetable.id);
    train_ltd3.start_departure_time = Time::new(12, 20, 0);
    train_ltd3.template_segments.push(TemplateSegment {
        template_train_id: manager
            .project
            .railway
            .find_template_train_by_name("神姫線下り-急行-基本Ｐ-湊川→姫路")
            .unwrap()
            .id,
        start_station_id: manager
            .project
            .railway
            .find_station_by_name("湊川")
            .unwrap()
            .id,
        end_station_id: manager
            .project
            .railway
            .find_station_by_name("姫路")
            .unwrap()
            .id,
    });
    manager
        .project
        .railway
        .trains
        .insert(train_ltd3.id, train_ltd3.clone());

    // 12:02発湊川発姫路行普通
    let mut train_local = Train::new(TrainId::new(manager.project.id_issuer.next()), timetable.id);
    train_local.start_departure_time = Time::new(12, 2, 0);
    train_local.template_segments.push(TemplateSegment {
        template_train_id: manager
            .project
            .railway
            .find_template_train_by_name("神姫線下り-普通-基本Ｐ-湊川→姫路")
            .unwrap()
            .id,
        start_station_id: manager
            .project
            .railway
            .find_station_by_name("湊川")
            .unwrap()
            .id,
        end_station_id: manager
            .project
            .railway
            .find_station_by_name("姫路")
            .unwrap()
            .id,
    });
    manager
        .project
        .railway
        .trains
        .insert(train_local.id, train_local.clone());

    // 11:30発姫路発湊川行普通
    let mut train_local_up =
        Train::new(TrainId::new(manager.project.id_issuer.next()), timetable.id);
    train_local_up.start_departure_time = Time::new(11, 30, 0);
    train_local_up.template_segments.push(TemplateSegment {
        template_train_id: manager
            .project
            .railway
            .find_template_train_by_name("神姫線上り-普通-基本Ｐ-姫路→湊川")
            .unwrap()
            .id,
        start_station_id: manager
            .project
            .railway
            .find_station_by_name("姫路")
            .unwrap()
            .id,
        end_station_id: manager
            .project
            .railway
            .find_station_by_name("湊川")
            .unwrap()
            .id,
    });
    manager
        .project
        .railway
        .trains
        .insert(train_local_up.id, train_local_up.clone());

    {
        let stations = vec![
            "湊川",
            "会下山",
            "長田",
            "板宿",
            "妙法寺",
            "昴麓園",
            "奥畑",
            "玉子温泉",
            "陣屋",
            "大沢",
            "多聞",
            "明舞",
            "大蔵谷",
            "明石",
            "西新町",
            "林崎",
            "藤江",
            "中八木",
            "江井ヶ島",
            "西江井ヶ島",
            "魚住",
            "東二見",
            "西二見",
            "阿閇",
            "別府",
            "浜の宮",
            "尾上の松",
            "高砂",
            "荒井",
            "伊保",
            "曽根",
            "大塩",
            "的形",
            "八家",
            "白浜の宮",
            "妻鹿",
            "飾磨",
            "亀山",
            "手柄",
            "姫路",
        ];
        for window in stations.windows(2) {
            let start = window[0];
            let end = window[1];

            let segment = manager
                .project
                .railway
                .find_segment_by_name(start, end)
                .unwrap();
            let segment_id = segment.segment_id;

            timetable.segment_train_orders.insert(
                segment_id,
                SegmentTrainOrders {
                    prograde: SegmentTrainOrder {
                        order: vec![],
                        segment_id,
                        is_reversed: false,
                        properties: ExtensionProperty::new(),
                    },
                    retrograde: SegmentTrainOrder {
                        order: vec![],
                        segment_id,
                        is_reversed: true,
                        properties: ExtensionProperty::new(),
                    },
                },
            );
        }
    }

    // 列車順序情報
    {
        // 湊川→明石
        // train_ltd1 → train_local → train_ltd2 → train_ltd3
        let stations = vec![
            "湊川",
            "会下山",
            "長田",
            "板宿",
            "妙法寺",
            "昴麓園",
            "奥畑",
            "玉子温泉",
            "陣屋",
            "大沢",
            "多聞",
            "明舞",
            "大蔵谷",
            "明石",
        ];
        for window in stations.windows(2) {
            let start = window[0];
            let end = window[1];

            let segment = manager
                .project
                .railway
                .find_segment_by_name(start, end)
                .unwrap();
            let segment_id = segment.segment_id;

            timetable
                .segment_train_orders
                .get_mut(&segment_id)
                .unwrap()
                .prograde
                .order = vec![train_ltd1.id, train_local.id, train_ltd2.id, train_ltd3.id];
        }
    }
    {
        // 明石→高砂
        // train_ltd1 → train_ltd2 → train_local → train_ltd3
        let stations = vec![
            "明石",
            "西新町",
            "林崎",
            "藤江",
            "中八木",
            "江井ヶ島",
            "西江井ヶ島",
            "魚住",
            "東二見",
            "西二見",
            "阿閇",
            "別府",
            "浜の宮",
            "尾上の松",
            "高砂",
        ];
        for window in stations.windows(2) {
            let start = window[0];
            let end = window[1];

            let segment = manager
                .project
                .railway
                .find_segment_by_name(start, end)
                .unwrap();
            let segment_id = segment.segment_id;

            timetable
                .segment_train_orders
                .get_mut(&segment_id)
                .unwrap()
                .prograde
                .order = vec![train_ltd1.id, train_ltd2.id, train_local.id, train_ltd3.id];
        }
    }
    {
        // 高砂→姫路
        // train_ltd1 → train_ltd2 → train_ltd3 → train_local
        let stations = vec![
            "高砂",
            "荒井",
            "伊保",
            "曽根",
            "大塩",
            "的形",
            "八家",
            "白浜の宮",
            "妻鹿",
            "飾磨",
            "亀山",
            "手柄",
            "姫路",
        ];
        for window in stations.windows(2) {
            let start = window[0];
            let end = window[1];

            let segment = manager
                .project
                .railway
                .find_segment_by_name(start, end)
                .unwrap();
            let segment_id = segment.segment_id;

            timetable
                .segment_train_orders
                .get_mut(&segment_id)
                .unwrap()
                .prograde
                .order = vec![train_ltd1.id, train_ltd2.id, train_ltd3.id, train_local.id];
        }
    }
    {
        // 湊川→明石
        // train_ltd1 → train_local → train_ltd2 → train_ltd3
        let mut stations = vec![
            "湊川",
            "会下山",
            "長田",
            "板宿",
            "妙法寺",
            "昴麓園",
            "奥畑",
            "玉子温泉",
            "陣屋",
            "大沢",
            "多聞",
            "明舞",
            "大蔵谷",
            "明石",
            "西新町",
            "林崎",
            "藤江",
            "中八木",
            "江井ヶ島",
            "西江井ヶ島",
            "魚住",
            "東二見",
            "西二見",
            "阿閇",
            "別府",
            "浜の宮",
            "尾上の松",
            "高砂",
            "荒井",
            "伊保",
            "曽根",
            "大塩",
            "的形",
            "八家",
            "白浜の宮",
            "妻鹿",
            "飾磨",
            "亀山",
            "手柄",
            "姫路",
        ];
        stations.reverse();

        for window in stations.windows(2) {
            let start = window[0];
            let end = window[1];

            let segment = manager
                .project
                .railway
                .find_segment_by_name(start, end)
                .unwrap();
            let segment_id = segment.segment_id;

            timetable
                .segment_train_orders
                .get_mut(&segment_id)
                .unwrap()
                .retrograde
                .order = vec![train_local_up.id];
        }
    }

    if is_detail {
        // 12:30から2分ごとに列車を追加
        let stations = vec![
            "湊川",
            "会下山",
            "長田",
            "板宿",
            "妙法寺",
            "昴麓園",
            "奥畑",
            "玉子温泉",
            "陣屋",
            "大沢",
            "多聞",
            "明舞",
            "大蔵谷",
            "明石",
            "西新町",
            "林崎",
            "藤江",
            "中八木",
            "江井ヶ島",
            "西江井ヶ島",
            "魚住",
            "東二見",
            "西二見",
            "阿閇",
            "別府",
            "浜の宮",
            "尾上の松",
            "高砂",
            "荒井",
            "伊保",
            "曽根",
            "大塩",
            "的形",
            "八家",
            "白浜の宮",
            "妻鹿",
            "飾磨",
            "亀山",
            "手柄",
            "姫路",
        ];

        for i in 0..1080 * 2 {
            let mut train_local =
                Train::new(TrainId::new(manager.project.id_issuer.next()), timetable.id);
            train_local.start_departure_time = Time::new(12, 30 + i * 2, 0);
            train_local.template_segments.push(TemplateSegment {
                template_train_id: manager
                    .project
                    .railway
                    .find_template_train_by_name("神姫線下り-普通-基本Ｐ-湊川→姫路")
                    .unwrap()
                    .id,
                start_station_id: manager
                    .project
                    .railway
                    .find_station_by_name("湊川")
                    .unwrap()
                    .id,
                end_station_id: manager
                    .project
                    .railway
                    .find_station_by_name("姫路")
                    .unwrap()
                    .id,
            });
            manager
                .project
                .railway
                .trains
                .insert(train_local.id, train_local.clone());

            for window in stations.windows(2) {
                let start = window[0];
                let end = window[1];

                let segment = manager
                    .project
                    .railway
                    .find_segment_by_name(start, end)
                    .unwrap();
                let segment_id = segment.segment_id;

                let order = timetable.segment_train_orders.get_mut(&segment_id).unwrap();
                order.prograde.order.push(train_local.id);
            }
        }
    }

    if is_detail {
        // 12:30から2分ごとに列車を追加
        let mut stations = vec![
            "湊川",
            "会下山",
            "長田",
            "板宿",
            "妙法寺",
            "昴麓園",
            "奥畑",
            "玉子温泉",
            "陣屋",
            "大沢",
            "多聞",
            "明舞",
            "大蔵谷",
            "明石",
            "西新町",
            "林崎",
            "藤江",
            "中八木",
            "江井ヶ島",
            "西江井ヶ島",
            "魚住",
            "東二見",
            "西二見",
            "阿閇",
            "別府",
            "浜の宮",
            "尾上の松",
            "高砂",
            "荒井",
            "伊保",
            "曽根",
            "大塩",
            "的形",
            "八家",
            "白浜の宮",
            "妻鹿",
            "飾磨",
            "亀山",
            "手柄",
            "姫路",
        ];
        stations.reverse();
        let stations = stations;

        for i in 0..1080 * 2 {
            let mut train_local =
                Train::new(TrainId::new(manager.project.id_issuer.next()), timetable.id);
            train_local.start_departure_time = Time::new(12, 30 + i * 2, 0);
            train_local.template_segments.push(TemplateSegment {
                template_train_id: manager
                    .project
                    .railway
                    .find_template_train_by_name("神姫線上り-普通-基本Ｐ-姫路→湊川")
                    .unwrap()
                    .id,
                start_station_id: manager
                    .project
                    .railway
                    .find_station_by_name("姫路")
                    .unwrap()
                    .id,
                end_station_id: manager
                    .project
                    .railway
                    .find_station_by_name("湊川")
                    .unwrap()
                    .id,
            });
            manager
                .project
                .railway
                .trains
                .insert(train_local.id, train_local.clone());

            for window in stations.windows(2) {
                let start = window[0];
                let end = window[1];

                let segment = manager
                    .project
                    .railway
                    .find_segment_by_name(start, end)
                    .unwrap();
                let segment_id = segment.segment_id;

                let order = timetable.segment_train_orders.get_mut(&segment_id).unwrap();
                order.retrograde.order.push(train_local.id);
            }
        }
    }

    manager
        .project
        .railway
        .timetables
        .insert(timetable.id, timetable);
}

fn add_diagram_view_setting(manager: &mut CommandManager) {
    let stations1 = vec![
        "湊川",
        "会下山",
        "長田",
        "板宿",
        "妙法寺",
        "昴麓園",
        "奥畑",
        "玉子温泉",
        "陣屋",
        "大沢",
        "多聞",
        "明舞",
        "大蔵谷",
        "明石",
    ];
    let stations2: Vec<_> = vec![
        "明石",
        "西新町",
        "林崎",
        "藤江",
        "中八木",
        "江井ヶ島",
        "西江井ヶ島",
        "魚住",
        "東二見",
        "西二見",
        "阿閇",
        "別府",
        "浜の宮",
        "尾上の松",
        "高砂",
        "荒井",
        "伊保",
        "曽根",
        "大塩",
        "的形",
        "八家",
        "白浜の宮",
        "妻鹿",
        "飾磨",
        "亀山",
        "手柄",
        "姫路",
    ]
    .into_iter()
    .rev()
    .collect();

    let id = manager.project.id_issuer.next();
    let mut segments = vec![];

    for window in stations1.windows(2) {
        let start = window[0];
        let end = window[1];

        let segment = manager
            .project
            .railway
            .find_segment_by_name(start, end)
            .unwrap();
        let segment_id = segment.segment_id;

        segments.push(DiagramViewSegment::StationBetween {
            segment: SegmentRef {
                segment_id,
                is_reversed: false,
            },
        })
    }

    segments.push(DiagramViewSegment::Black { scale: 1.0 });

    for window in stations2.windows(2) {
        let start = window[0];
        let end = window[1];

        let segment = manager
            .project
            .railway
            .find_segment_by_name(start, end)
            .unwrap();
        let segment_id = segment.segment_id;

        segments.push(DiagramViewSegment::StationBetween {
            segment: SegmentRef {
                segment_id,
                is_reversed: true,
            },
        })
    }

    let settings = DiagramViewSettings {
        id: DiagramViewSettingsId::new(id),
        name: "てすと".to_string(),
        segments,
        properties: ExtensionProperty::new(),
    };

    manager
        .project
        .views
        .diagram_views
        .insert(settings.id, settings);
}

fn add_headway_settings(manager: &mut CommandManager) {
    let railway = &mut manager.project.railway;

    // 1. 全体既定値
    //    到着系・出発系は 2 分、同一番線は 3 分を既定とする。
    railway.headway.defaults = HeadwayValues {
        arrival_arrival: ArrivalArrivalHeadway {
            stop_stop: Time::new(0, 2, 0),
            stop_pass: Time::new(0, 3, 0),
            pass_stop: Time::new(0, 3, 0),
        },
        departure_departure: DepartureDepartureHeadway {
            stop_stop: Time::new(0, 2, 0),
            stop_pass: Time::new(0, 3, 0),
            pass_stop: Time::new(0, 3, 0),
        },
        arrival_departure: ArrivalDepartureHeadway {
            stop_stop: Time::new(0, 3, 0),
            stop_pass: Time::new(0, 4, 0),
            pass_stop: Time::new(0, 4, 0),
            pass_pass: Time::new(0, 5, 0),
        },
        turnaround: Time::new(0, 4, 0),
        single_track: Time::new(0, 5, 0),
    };

    // 2. 駅既定値（梅田）
    //    梅田では着々時隔だけを 2 分 30 秒に上書きする。
    let umeda_id = railway.find_station_by_name("梅田").unwrap().id;
    let mut umeda_values = HeadwayValues::default();
    umeda_values.arrival_arrival.stop_stop = Time::new(0, 2, 30);
    railway.headway.set_station_defaults(umeda_id, umeda_values);

    // 3. 駅固有ルール（梅田・1番線 → 2番線の着々時隔）
    //    駅既定値より具体的な条件を指定して 3 分にする。
    let umeda_track_1 = railway
        .tracks
        .values()
        .find(|track| track.station_id == umeda_id && track.name == "1番線")
        .unwrap()
        .id;
    let umeda_track_2 = railway
        .tracks
        .values()
        .find(|track| track.station_id == umeda_id && track.name == "2番線")
        .unwrap()
        .id;
    railway.headway.set_rule(
        umeda_id,
        HeadwayRule {
            kind: HeadwayKind::ArrivalArrival,
            stop_pattern: Some(StopPattern::StopStop),
            preceding_segment_id: None,
            following_segment_id: None,
            preceding_track_id: Some(umeda_track_1),
            following_track_id: Some(umeda_track_2),
            interval: Time::new(0, 3, 0),
        },
    );
}

/// `times/` 以下の列車パターン TSV をすべて読み込み、テンプレート列車を登録する。
fn add_all_template_trains(manager: &mut CommandManager) {
    let files: [(&str, TrackDirection, &str); 38] = [
        (
            "阪神線下り",
            TrackDirection::Down,
            include_str!("./times/001_hanshin-down.tsv"),
        ),
        (
            "阪神線上り",
            TrackDirection::Up,
            include_str!("./times/001_hanshin-up.tsv"),
        ),
        (
            "第二阪神線下り",
            TrackDirection::Down,
            include_str!("./times/003_hanshin_new-down.tsv"),
        ),
        (
            "第二阪神線上り",
            TrackDirection::Up,
            include_str!("./times/003_hanshin_new-up.tsv"),
        ),
        (
            "十三線下り",
            TrackDirection::Down,
            include_str!("./times/004_juso-down.tsv"),
        ),
        (
            "十三線上り",
            TrackDirection::Up,
            include_str!("./times/004_juso-up.tsv"),
        ),
        (
            "海岸線下り",
            TrackDirection::Down,
            include_str!("./times/005_kaigan-down.tsv"),
        ),
        (
            "海岸線上り",
            TrackDirection::Up,
            include_str!("./times/005_kaigan-up.tsv"),
        ),
        (
            "武庫川線下り",
            TrackDirection::Down,
            include_str!("./times/006_mukogawa-down.tsv"),
        ),
        (
            "武庫川線上り",
            TrackDirection::Up,
            include_str!("./times/006_mukogawa-up.tsv"),
        ),
        (
            "武庫川連絡線下り",
            TrackDirection::Down,
            include_str!("./times/007_mukogawa_renraku-down.tsv"),
        ),
        (
            "武庫川連絡線上り",
            TrackDirection::Up,
            include_str!("./times/007_mukogawa_renraku-up.tsv"),
        ),
        (
            "尼宝線下り",
            TrackDirection::Down,
            include_str!("./times/011_amaho-down.tsv"),
        ),
        (
            "尼宝線上り",
            TrackDirection::Up,
            include_str!("./times/011_amaho-up.tsv"),
        ),
        (
            "有馬線下り",
            TrackDirection::Down,
            include_str!("./times/012_arima-down.tsv"),
        ),
        (
            "有馬線上り",
            TrackDirection::Up,
            include_str!("./times/012_arima-up.tsv"),
        ),
        (
            "西大阪線下り",
            TrackDirection::Down,
            include_str!("./times/021_nishiosaka-down.tsv"),
        ),
        (
            "西大阪線上り",
            TrackDirection::Up,
            include_str!("./times/021_nishiosaka-up.tsv"),
        ),
        (
            "神姫線下り",
            TrackDirection::Down,
            include_str!("./times/031_shinki-down.tsv"),
        ),
        (
            "神姫線上り",
            TrackDirection::Up,
            include_str!("./times/031_shinki-up.tsv"),
        ),
        (
            "福崎線下り",
            TrackDirection::Down,
            include_str!("./times/033_fukusaki-down.tsv"),
        ),
        (
            "福崎線上り",
            TrackDirection::Up,
            include_str!("./times/033_fukusaki-up.tsv"),
        ),
        (
            "太山寺線下り",
            TrackDirection::Down,
            include_str!("./times/034_taisanji-down.tsv"),
        ),
        (
            "太山寺線上り",
            TrackDirection::Up,
            include_str!("./times/034_taisanji-up.tsv"),
        ),
        (
            "加東線下り",
            TrackDirection::Down,
            include_str!("./times/035_kato-down.tsv"),
        ),
        (
            "加東線上り",
            TrackDirection::Up,
            include_str!("./times/035_kato-up.tsv"),
        ),
        (
            "明美線下り",
            TrackDirection::Down,
            include_str!("./times/036_meimi-down.tsv"),
        ),
        (
            "明美線上り",
            TrackDirection::Up,
            include_str!("./times/036_meimi-up.tsv"),
        ),
        (
            "岡山線下り",
            TrackDirection::Down,
            include_str!("./times/037_okayama-down.tsv"),
        ),
        (
            "岡山線上り",
            TrackDirection::Up,
            include_str!("./times/037_okayama-up.tsv"),
        ),
        (
            "御津線下り",
            TrackDirection::Down,
            include_str!("./times/038_mitsu-down.tsv"),
        ),
        (
            "御津線上り",
            TrackDirection::Up,
            include_str!("./times/038_mitsu-up.tsv"),
        ),
        (
            "龍野線下り",
            TrackDirection::Down,
            include_str!("./times/041_seiban-down.tsv"),
        ),
        (
            "龍野線上り",
            TrackDirection::Up,
            include_str!("./times/041_seiban-up.tsv"),
        ),
        (
            "山崎線下り",
            TrackDirection::Down,
            include_str!("./times/043_yamasaki-down.tsv"),
        ),
        (
            "山崎線上り",
            TrackDirection::Up,
            include_str!("./times/043_yamasaki-up.tsv"),
        ),
        (
            "姫路線下り",
            TrackDirection::Down,
            include_str!("./times/044_himeji-down.tsv"),
        ),
        (
            "姫路線上り",
            TrackDirection::Up,
            include_str!("./times/044_himeji-up.tsv"),
        ),
    ];
    for (line_name, direction, input) in files {
        add_template_trains(manager, line_name, direction, input);
    }
}

pub fn get_test_data() -> WeaverailProject {
    let mut manager = CommandManager::new(Box::new(EmptyEventEmitter));
    // add_stations(&mut manager);
    add_new_stations(&mut manager);
    add_lines(&mut manager);
    add_train_types(&mut manager);
    add_all_template_trains(&mut manager);
    add_test_train(&mut manager, true);
    add_diagram_view_setting(&mut manager);
    add_headway_settings(&mut manager);
    manager.project
}

pub fn get_test_data_shortly() -> WeaverailProject {
    let mut manager = CommandManager::new(Box::new(EmptyEventEmitter));
    add_stations(&mut manager);
    add_lines(&mut manager);
    add_train_types(&mut manager);
    add_all_template_trains(&mut manager);
    add_test_train(&mut manager, false);
    add_diagram_view_setting(&mut manager);
    add_headway_settings(&mut manager);
    manager.project
}

#[test]
fn test() {
    use weaverail_model::primitives::total_sizable::TotalSizable;

    let start = std::time::Instant::now();
    let project = get_test_data();
    let duration = start.elapsed();
    println!("モデル初期化時間: {}ms", duration.as_millis());
    println!("モデルのサイズ: {}", project.get_total_memory_size());

    let mut file = std::fs::File::create("./test.ron").unwrap();
    let serialized = ron::to_string(&project).unwrap();
    let bytes = serialized.as_bytes();
    let bytes = zstd::encode_all(bytes, 0).unwrap();
    std::io::Write::write(&mut file, bytes.as_slice()).unwrap();
}

#[test]
fn test_headway_settings_cascade() {
    use weaverail_model::model::HeadwayCondition;

    let project = get_test_data_shortly();
    let railway = &project.railway;
    let umeda = railway.find_station_by_name("梅田").unwrap();
    let track_1 = railway
        .tracks
        .values()
        .find(|track| track.station_id == umeda.id && track.name == "1番線")
        .unwrap();
    let track_2 = railway
        .tracks
        .values()
        .find(|track| track.station_id == umeda.id && track.name == "2番線")
        .unwrap();
    let condition = |preceding_track, following_track| HeadwayCondition {
        kind: HeadwayKind::ArrivalArrival,
        stop_pattern: StopPattern::StopStop,
        preceding_segment_id: None,
        following_segment_id: None,
        preceding_track_id: Some(preceding_track),
        following_track_id: Some(following_track),
    };

    // 駅固有ルール: 梅田の 1 番線 → 2 番線は 3 分
    assert_eq!(
        railway
            .headway
            .resolve(umeda.id, &condition(track_1.id, track_2.id)),
        Some(Time::new(0, 3, 0))
    );
    // 駅既定値: 梅田のその他の着々時隔は 2 分 30 秒
    assert_eq!(
        railway
            .headway
            .resolve(umeda.id, &condition(track_2.id, track_1.id)),
        Some(Time::new(0, 2, 30))
    );
    // 駅固有ルール・駅既定値のない駅は全体既定値の 2 分
    let fukushima = railway.find_station_by_name("福島").unwrap();
    assert_eq!(
        railway
            .headway
            .resolve(fukushima.id, &condition(track_1.id, track_2.id)),
        Some(Time::new(0, 2, 0))
    );
}

#[test]
fn test_hanshin_down_template_trains() {
    let project = get_test_data_shortly();
    let railway = &project.railway;

    let down_templates = railway
        .template_trains
        .values()
        .filter(|template_train| template_train.name.starts_with("阪神線下り-"))
        .count();
    assert_eq!(down_templates, 61);

    let local = railway
        .find_template_train_by_name("阪神線下り-普通-基本Ｐ-梅田→湊川")
        .expect("普通・基本Ｐのテンプレート列車がありません");
    assert_eq!(local.segments.len(), 35);
    assert_eq!(
        local.start_station.station_id,
        railway.find_station_by_name("梅田").unwrap().id
    );
    assert_eq!(
        local.segments.last().unwrap().station.station_id,
        railway.find_station_by_name("湊川").unwrap().id
    );
    // 梅田→福島は 80 秒
    assert_eq!(
        local.segments[0].segment.running_time,
        Time::new_from_total_second(80)
    );
    // 福島の停車時分は 20 秒
    assert_eq!(
        local.segments[0].station.stop_time,
        StopType::Stop(Time::new(0, 0, 20))
    );

    let semi_express = railway
        .find_template_train_by_name("阪神線下り-準急-基本Ｐ-梅田→湊川")
        .expect("準急・基本Ｐのテンプレート列車がありません");
    let yodogawa = semi_express
        .get_stations()
        .into_iter()
        .find(|station| station.station_id == railway.find_station_by_name("淀川").unwrap().id)
        .unwrap();
    assert_eq!(yodogawa.stop_time, StopType::Pass);

    assert!(
        railway
            .find_template_train_by_name("阪神線下り-回送-尼崎回送-尼崎→出屋敷")
            .is_some()
    );
}

#[test]
fn test_all_times_template_trains_loaded() {
    let project = get_test_data_shortly();
    let railway = &project.railway;

    let expected_counts = [
        ("阪神線下り-", 61),
        ("阪神線上り-", 61),
        ("第二阪神線下り-", 41),
        ("第二阪神線上り-", 41),
        ("十三線下り-", 2),
        ("十三線上り-", 2),
        ("海岸線下り-", 11),
        ("海岸線上り-", 11),
        ("武庫川線下り-", 9),
        ("武庫川線上り-", 9),
        ("武庫川連絡線下り-", 3),
        ("武庫川連絡線上り-", 3),
        ("尼宝線下り-", 32),
        ("尼宝線上り-", 32),
        ("有馬線下り-", 4),
        ("有馬線上り-", 4),
        ("西大阪線下り-", 11),
        ("西大阪線上り-", 11),
        ("神姫線下り-", 84),
        ("神姫線上り-", 84),
        ("福崎線下り-", 36),
        ("福崎線上り-", 36),
        ("太山寺線下り-", 2),
        ("太山寺線上り-", 2),
        ("加東線下り-", 5),
        ("加東線上り-", 5),
        ("明美線下り-", 12),
        ("明美線上り-", 12),
        ("岡山線下り-", 17),
        ("岡山線上り-", 17),
        ("御津線下り-", 3),
        ("御津線上り-", 3),
        ("龍野線下り-", 5),
        ("龍野線上り-", 5),
        ("山崎線下り-", 6),
        ("山崎線上り-", 6),
        ("姫路線下り-", 5),
        ("姫路線上り-", 5),
    ];

    for (prefix, expected) in expected_counts {
        let actual = railway
            .template_trains
            .values()
            .filter(|template_train| template_train.name.starts_with(prefix))
            .count();
        assert_eq!(
            actual, expected,
            "テンプレート列車数が一致しません: {prefix}"
        );
    }

    assert_eq!(railway.template_trains.len(), 698);

    let mut names = std::collections::HashSet::new();
    for template_train in railway.template_trains.values() {
        assert!(
            names.insert(template_train.name.as_str()),
            "テンプレート列車名が重複しています: {}",
            template_train.name
        );
    }
}
