use weaverail_model::{
    error::ModelError,
    model::{StationId, TemplateTrainSegment, Train, TrainId, WeaverailProject},
};

/// 列車を新規追加する。
///
/// 同一 ID がすでに存在する場合は `ModelError::DuplicateKey` を返す。
pub fn add_train(root: &mut WeaverailProject, train: Train) -> Result<(), ModelError> {
    root.railway.add_train(train)
}

/// 指定した列車 ID を削除し、削除前の列車を返す。
pub fn delete_train(root: &mut WeaverailProject, train_id: TrainId) -> Result<Train, ModelError> {
    root.railway.delete_train(train_id)
}

/// 列車が通過する駅 ID を順序付きで取得する。
pub fn get_train_stations(
    root: &WeaverailProject,
    train: &Train,
) -> Result<Vec<StationId>, ModelError> {
    root.railway.get_train_stations(train)
}

/// 列車が通過するテンプレート駅間の一覧を取得する。
pub fn get_train_segment(
    root: &WeaverailProject,
    train: &Train,
) -> Result<Vec<TemplateTrainSegment>, ModelError> {
    root.railway.get_train_segment(train)
}

/// 列車の参照整合性を検証する。
pub fn validate_train(root: &WeaverailProject, train_id: TrainId) -> Result<(), ModelError> {
    let report = crate::validation::Validator::with_default_rules().validate_scope(
        root,
        crate::validation::ValidationScope::Object(weaverail_model::identity::ObjectId::from(
            train_id,
        )),
    );
    let prefix = format!("railway.trains[{train_id}]");
    if report
        .errors()
        .any(|d| d.path.as_deref().is_some_and(|p| p.starts_with(&prefix)))
    {
        return Err(ModelError::ObjectNotFound);
    }
    root.railway
        .trains
        .get(&train_id)
        .ok_or(ModelError::ObjectNotFound)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use weaverail_model::model::{id::WeaverailId, timetable::TimetableId};

    #[test]
    fn operation_add_and_delete_train_matches_model_behavior() {
        let mut root = WeaverailProject::default();
        let timetable_id = TimetableId::new(WeaverailId::new(1));
        let train_id = TrainId::new(WeaverailId::new(2));
        let train = Train::new(train_id, timetable_id);

        assert!(add_train(&mut root, train.clone()).is_ok());
        assert_eq!(root.railway.trains.len(), 1);

        let removed = delete_train(&mut root, train_id);
        assert!(removed.is_ok());
        assert_eq!(removed.unwrap().id, train_id);
    }

    #[test]
    fn operation_validate_train_matches_model_behavior() {
        let mut root = WeaverailProject::default();
        let timetable_id = TimetableId::new(WeaverailId::new(1));
        root.railway
            .add_timetable(weaverail_model::model::Timetable::new(timetable_id, "平日"))
            .unwrap();
        let train_id = TrainId::new(WeaverailId::new(2));
        let mut train = Train::new(train_id, timetable_id);
        train.name = "試運転".to_string();
        add_train(&mut root, train).unwrap();

        let report = crate::validation::validate_project(&root);
        assert!(
            validate_train(&root, train_id).is_ok(),
            "diagnostics: {:?}",
            report.diagnostics
        );
        assert!(validate_train(&root, TrainId::new(WeaverailId::new(99))).is_err());
    }

    #[test]
    fn operation_get_train_segment_works() {
        let root = WeaverailProject::default();
        let train_id = TrainId::new(WeaverailId::new(2));
        let train = Train::new(train_id, TimetableId::new(WeaverailId::new(1)));

        let segments = get_train_segment(&root, &train);
        assert!(segments.is_ok());
        assert!(segments.unwrap().is_empty());
    }
}
