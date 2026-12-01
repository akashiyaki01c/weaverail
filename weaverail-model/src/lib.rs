//! Weaverail で使うデータ構造を定義するクレート
//!
//! `weaverail-model` は Weaverail プロジェクトの正規データ構造を提供する
//! 鉄道データ、ビュー定義、識別子、計算結果、エラー型など、他クレートや
//! フロントエンド連携で共有する型をこのクレートに集約する
//!
//! # 主なモジュール
//!
//! - [`project`]: プロジェクト全体の正規データ構造 [`project::WeaverailProject`]
//! - [`railway_data`]: 駅、路線、列車などの鉄道データ
//! - [`views`]: ダイヤグラムなどの表示・編集ビュー
//! - [`model`]: 駅、路線、列車、時刻表などのドメイン型
//! - [`identity`]: オブジェクト ID と参照
//! - [`error`]: モデル操作のエラー
//! - [`result_weft`], [`result_warp`], [`result_svg`]: 計算結果型
//! - [`stats`]: プロジェクト規模の集計
//!
//! # 直列化
//!
//! 多くの型は `serde` の `Serialize` / `Deserialize` を実装する
//! フロントエンド向けの型定義は `ts-rs` により生成する

pub mod diagram_logical_coord;
pub mod dna;
pub mod error;
pub mod event;
pub mod id_issuer;
pub mod identity;
pub mod metadata;
pub mod model;
pub mod path;
pub mod primitives;
pub mod project;
pub mod railway_data;
pub mod result_svg;
pub mod result_warp;
pub mod result_weft;
pub mod rna;
pub mod stats;
pub mod train_order;
pub mod views;
