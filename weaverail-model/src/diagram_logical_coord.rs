//! ダイヤグラムの論理座標と変換

use serde::{Deserialize, Serialize};

/// ダイヤグラム上の論理座標
#[derive(ts_rs::TS, Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct DiagramLogicalCoord {
    /// 論理 X 座標
    pub x: f64,
    /// 論理 Y 座標
    pub y: f64,
}

impl DiagramLogicalCoord {
    /// 論理座標を作成する
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// 論理座標を別の論理座標へ変換する設定
#[derive(ts_rs::TS, Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct DiagramLogicalConvert {
    /// X 軸方向の拡大率
    pub scale_x: f64,
    /// Y 軸方向の拡大率
    pub scale_y: f64,
    /// X 軸方向のオフセット
    pub offset_x: f64,
    /// Y 軸方向のオフセット
    pub offset_y: f64,
}

impl DiagramLogicalConvert {
    /// 論理座標を変換する
    pub fn convert(&self, coord: DiagramLogicalCoord) -> DiagramLogicalCoord {
        DiagramLogicalCoord::new(
            coord.x * self.scale_x + self.offset_x,
            coord.y * self.scale_y + self.offset_y,
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::diagram_logical_coord::{DiagramLogicalConvert, DiagramLogicalCoord};
    use ts_rs::{Config, TS};

    #[test]
    fn export_types() {
        let cfg = Config::new();
        DiagramLogicalCoord::export_all(&cfg).expect("TS export failed");
        DiagramLogicalConvert::export_all(&cfg).expect("TS export failed");
    }
}
