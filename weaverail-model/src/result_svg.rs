//! ダイヤグラム SVG 生成の結果型

use serde::{Deserialize, Serialize};

use crate::model::train::TrainId;

/// SVG 描画に必要な列車線データ
#[derive(ts_rs::TS, Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct ResultSvg {
    /// 描画対象の列車線
    pub trains: Vec<ResultSvgTrain>,
}

/// 1 列車分の SVG パスデータ
#[derive(ts_rs::TS, Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct ResultSvgTrain {
    /// 対象の列車 ID
    pub train_id: TrainId,
    /// SVG の path 要素に使う `d` 属性文字列
    pub path_string: String,
}

#[cfg(test)]
mod tests {
    use ts_rs::{Config, TS};

    use crate::result_svg::ResultSvg;
    #[test]
    fn export_types() {
        let cfg = Config::new();

        ResultSvg::export_all(&cfg).expect("TS export failed");
    }
}
