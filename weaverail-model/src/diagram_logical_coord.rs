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

    #[test]
    fn convert_applies_scale_and_offset() {
        let convert = DiagramLogicalConvert {
            scale_x: 2.0,
            scale_y: 3.0,
            offset_x: 10.0,
            offset_y: -5.0,
        };
        let result = convert.convert(DiagramLogicalCoord::new(4.0, 6.0));
        assert_eq!(result, DiagramLogicalCoord::new(18.0, 13.0));
    }

    #[test]
    fn default_convert_collapses_to_origin() {
        let convert = DiagramLogicalConvert::default();
        assert_eq!(
            convert.convert(DiagramLogicalCoord::new(1.5, 2.5)),
            DiagramLogicalCoord::new(0.0, 0.0)
        );
    }

    #[test]
    fn unit_scale_is_identity() {
        let convert = DiagramLogicalConvert {
            scale_x: 1.0,
            scale_y: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
        };
        let coord = DiagramLogicalCoord::new(1.5, 2.5);
        assert_eq!(convert.convert(coord.clone()), coord);
    }
}
