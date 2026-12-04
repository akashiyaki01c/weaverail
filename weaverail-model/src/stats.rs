//! プロジェクト規模の集計

/// `WeaverailProject` の規模とメモリ概算
#[derive(Clone, PartialEq, Debug, Default)]
/// `WeaverailProject` の規模とメモリ概算。
pub struct ProjectStats {
    /// 駅数
    pub station_count: usize,
    /// 番線数
    pub track_count: usize,
    /// 駅間数
    pub segment_count: usize,
    /// 路線数
    pub line_count: usize,
    /// 列車種別数
    pub train_type_count: usize,
    /// テンプレート列車数
    pub template_train_count: usize,
    /// 時刻表数
    pub timetable_count: usize,
    /// 列車数
    pub train_count: usize,
    /// ダイヤグラムビュー数
    pub diagram_view_count: usize,
    /// スタック上のメモリ概算（バイト）
    pub stack_memory_bytes: usize,
    /// ヒープ上のメモリ概算（バイト）
    pub heap_memory_bytes: usize,
    /// 合計メモリ概算（バイト）
    pub total_memory_bytes: usize,
}
