# Architecture of Weaverail

Weaverailアーキテクチャ概要図

```mermaid
graph TD
    subgraph Frontend [React / TypeScript UI]
        API[Weaverail API]
		APP[Weaverail APP]
		CoreExt[Weaverail Core Extensions]
		Extensions[Weaverail Extensions]
		Types[Weaverail Types]
    end

    subgraph IPC [Tauri Command Bridge]
        Commands[Invoke Commands]
    end

	subgraph TauriCore [Tauri Core]
        Tauri[TauriCore]
    end

    subgraph Backend [Rust Core]
        WarpRail[Warp Rail]
		WeftRail[Weft Rail]
		WeaverailIO[Weaverail IO]
		WeaverailModel[Weaverail Model]
		WeaverailObject[Weaverail Object]
		WeaverailOperation[Weaverail Operation]
    end

	Extensions --> API

    API --> Types
	Commands --> API
    Commands <--> Tauri
	APP --> API
	APP --> CoreExt
	APP --> Extensions
	APP --> Types
    
	Tauri --> WeaverailOperation
	Tauri --> WeftRail
	Tauri --> WarpRail
	Tauri --> WeaverailIO
	Tauri --> WeaverailModel
	WeaverailOperation --> WeaverailModel
	WeaverailModel --> WeaverailObject
	WarpRail --> WeaverailModel
	WeftRail --> WeaverailModel
	WarpRail --> WeftRail
	WeaverailIO --> WeaverailModel
```

## コンポーネント定義

### Backend (Rust)

- weaverail
	Tauriを用いたFrontendとのインタフェースを担うクレート
- warp-rail
	ダイヤグラム上のY座標を求めるクレート
- weaverail-io
	プロジェクトファイルの入出力を担うクレート
- weaverail-model
	Weaverailで用いるデータ構造を定義するクレート
- weaverail-object
	データ構造定義で用いるヘルパ関数を定義するクレート
- weaverail-operation
	モデルに対するCRUD操作や状態遷移、ビジネスロジックを担うクレート
- weft-rail
	各種制約から列車時刻を算出するクレート

### Frontend (React+TypeScript)

- @weaverail/api
	Tauriを用いたBackendとのインタフェースを担うパッケージ
- @weaverail/app
	Tauriを用いたUIの管理を担うパッケージ
- @weaverail/core-extensions
	Weaverailに含まれるコア拡張機能の実装パッケージ
- @weaverail/extensions
	Weaverailで用いる拡張機能を定義するパッケージ
- @weaverail/types
	Weaverailで用いるデータ構造を定義するパッケージ

## 正規データモデル

`weaverail-model` の唯一の正規データ構造は `WeaverailProject` である。
`WeaverailProject` は `metadata` / `railway` / `views` / `id_issuer` / `version` / `properties` を保持し、
駅・番線・路線・列車などのドメインデータは `railway: RailwayData` に、ダイヤグラム表示設定は
`views: Views` の `diagram_views` に分離されている。

`CommandManager` は `project: WeaverailProject` を一つだけ保持し、Tauri コマンドとスクリプトからの
変更はすべて Command としてこのプロジェクトへ適用される。公開 IPC は `get_project` / `getProject()`
であり、旧来のルート取得用 IPC 名は廃止されている。

`weft-rail` と `warp-rail` は `&WeaverailProject` を読み取って計算結果を返す。列車順序の計算は
`weft-rail::shuutle::plan_train_order` が更新計画だけを返し、実際のモデル変更は
`weaverail-operation::SetTrainOrderCommand` が行う。
