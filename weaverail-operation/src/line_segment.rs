use weaverail_model::{
    error::ModelError,
    model::{LineSegment, LineSegmentId, WeaverailProject},
};

/// 駅間を新規追加する。
///
/// 既に同一 ID があれば `ModelError::DuplicateKey` を返す。
pub fn add_segment(root: &mut WeaverailProject, segment: LineSegment) -> Result<(), ModelError> {
    root.railway.add_segment(segment)
}

/// 指定した駅間 ID を削除し、前の値を返す。
///
/// 路線やテンプレート列車から参照されている場合は `ModelError::ExternalReferenced` を返す。
pub fn delete_segment(
    root: &mut WeaverailProject,
    segment_id: LineSegmentId,
) -> Result<LineSegment, ModelError> {
    root.railway.delete_segment(segment_id)
}

/// 駅間の参照先が整合しているか検証する。
pub fn validate_segment(
    root: &WeaverailProject,
    segment_id: LineSegmentId,
) -> Result<(), ModelError> {
    let report = crate::validation::Validator::with_default_rules().validate_scope(
        root,
        crate::validation::ValidationScope::Object(weaverail_model::identity::ObjectId::from(
            segment_id,
        )),
    );
    let prefix = format!("railway.segments[{segment_id}]");
    if report
        .errors()
        .any(|d| d.path.as_deref().is_some_and(|p| p.starts_with(&prefix)))
    {
        return Err(ModelError::ObjectNotFound);
    }
    root.railway
        .segments
        .get(&segment_id)
        .ok_or(ModelError::ObjectNotFound)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use weaverail_model::model::{id::WeaverailId, station::Station, station::StationId};

    #[test]
    fn operation_add_and_delete_segment_matches_model_behavior() {
        let mut root = WeaverailProject::default();
        let start = StationId::new(WeaverailId::new(10));
        let end = StationId::new(WeaverailId::new(11));
        root.railway
            .add_station(Station::new(start, "梅田"))
            .unwrap();
        root.railway.add_station(Station::new(end, "大阪")).unwrap();

        let segment_id = LineSegmentId::new(WeaverailId::new(1));
        let segment = LineSegment::new(segment_id, start, end);

        assert!(add_segment(&mut root, segment.clone()).is_ok());
        assert_eq!(root.railway.segments.len(), 1);

        let removed = delete_segment(&mut root, segment_id);
        assert!(removed.is_ok());
        assert_eq!(removed.unwrap().id, segment_id);
    }

    #[test]
    fn operation_validate_segment_matches_model_behavior() {
        let mut root = WeaverailProject::default();
        let start = StationId::new(WeaverailId::new(10));
        let end = StationId::new(WeaverailId::new(11));
        root.railway
            .add_station(Station::new(start, "梅田"))
            .unwrap();
        root.railway.add_station(Station::new(end, "大阪")).unwrap();

        let segment_id = LineSegmentId::new(WeaverailId::new(1));
        add_segment(&mut root, LineSegment::new(segment_id, start, end)).unwrap();

        assert!(validate_segment(&root, segment_id).is_ok());
        assert!(validate_segment(&root, LineSegmentId::new(WeaverailId::new(99))).is_err());
    }
}
