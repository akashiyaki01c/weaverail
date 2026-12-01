# Data Model of Weaverail

## プロジェクト構造

`WeaverailProject` が唯一の正規データモデルである。プロジェクト全体の項目と、ドメインデータ・
ビュー定義・ID 発行状態を以下のように分離して保持する。

| フィールド | 型 | 役割 |
|---|---|---|
| `metadata` | `ProjectMetadata` | プロジェクト名などの基本情報 |
| `railway` | `RailwayData` | 駅・番線・路線・列車などの鉄道ドメインデータ |
| `views` | `Views` | ダイヤグラム表示設定 (`diagram_views`) |
| `id_issuer` | `IdIssuer` | プロジェクト内で一意な ID の発行状態 |
| `version` | `u32` | 変更バージョン。キャッシュキーとしても利用する |
| `properties` | `ExtensionProperty` | プロジェクトの拡張プロパティ |

`CommandManager` は `project: WeaverailProject` のみを保持し、Undo/Redo もプロジェクト全体に対して
行う。下図は `railway` と `views` に含まれるドメインデータの関係を示す。

```mermaid
erDiagram

Station {
	StationId id PK
	string name
}

Track {
	TrackId id PK
	StationId station_id FK
	string name
}
Station ||--o{ Track : ""

LineSegment {
	LineSegmentId id PK
	StationId start_station FK
	StationId end_station FK
}
Station ||--o{ LineSegment : "start/end"

Line {
	LineId id PK
	string name
	SegmentRef_Array segments
}
Line ||--o{ SegmentRef : ""

SegmentRef {
	LineSegmentId segment_id FK
	bool is_reversed
}
LineSegment ||--o{ SegmentRef : ""

TrainType {
	TrainTypeId id PK
	string name
}

TemplateTrain {
	TemplateTrainId id PK
	string name
	TrainTypeId train_type_id FK
	TemplateTrainStation start_station
	TemplateTrainSegment_Or_Station_Array segments
}
TrainType ||--o{ TemplateTrain : ""

TemplateTrainSegment {
	TemplateTrainSegmentId id PK
	LineSegmentId segment_id FK
	bool is_reversed
	Time running_time
}
LineSegment ||--o{ TemplateTrainSegment : ""
TemplateTrain ||--o{ TemplateTrainSegment : ""

TemplateTrainStation {
	TemplateTrainStationId id PK
	StationId station_id FK
	TrackId track_id FK
	StopType stop_time
}
Station ||--o{ TemplateTrainStation : ""
Track ||--o{ TemplateTrainStation : ""
TemplateTrain ||--o{ TemplateTrainStation : ""

Timetable {
	TimetableId id PK
	string name
	SegmentTrainOrder_Array segment_train_orders
}
Timetable ||--o{ SegmentTrainOrder : ""

SegmentTrainOrder {
	LineSegmentId segment_id FK
	bool is_reversed
	TrainId_Array order FK
}
LineSegment ||--o{ SegmentTrainOrder : ""
Train ||--o{ SegmentTrainOrder : ""

Train {
	TrainId id PK
	TimetableId timetable_id FK
	TemplateSegment_Array template_segments
	Time start_departure_time
}
Timetable ||--o{ Train : ""
Train ||--o{ TemplateSegment : ""

TemplateSegment {
	TemplateTrainId template_train_id FK
	StationId start_station_id FK
	StationId end_station_id FK
}
Station ||--o{ TemplateSegment : "start/end"
TemplateTrain ||--o{ TemplateSegment : ""

DiagramViewSettings {
	DiagramViewSettingsId id PK
	string name
	DiagramViewSegment_Array segments
}
DiagramViewSettings ||--o{ DiagramViewSegment : ""

DiagramViewSegment {
	f32 scale
	SegmentRef segment
}
```

`DiagramViewSettings` の集合は `Views.diagram_views` に保持される。`Views` は `RailwayData` の
実体を所有せず、`SegmentRef` などを通じて `railway` 内のオブジェクトを参照する。
