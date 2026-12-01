use weaverail_model::{
    event::EmitEventType,
    model::LineSegmentId,
    project::WeaverailProject,
    train_order::TrainOrderPlan,
};

use super::{Command, CommandError, EventEmitter};

/// `weft-rail` が計算した列車順序の更新計画をモデルへ適用する操作。
#[derive(Clone, PartialEq, Debug)]
pub struct SetTrainOrderCommand {
    plan: TrainOrderPlan,
    old_orders: Vec<(LineSegmentId, bool, Vec<weaverail_model::model::TrainId>)>,
    old_template_segments: Vec<weaverail_model::model::TemplateSegment>,
}

impl SetTrainOrderCommand {
    pub fn new(project: &WeaverailProject, plan: TrainOrderPlan) -> Self {
        let old_orders = plan
            .segment_orders
            .iter()
            .filter_map(|update| {
                let timetable = project.railway.timetables.get(&plan.timetable_id)?;
                let orders = timetable.segment_train_orders.get(&update.segment_id)?;
                let order = if update.is_reversed {
                    &orders.retrograde
                } else {
                    &orders.prograde
                };
                Some((update.segment_id, update.is_reversed, order.order.clone()))
            })
            .collect();

        let old_template_segments = project
            .railway
            .trains
            .get(&plan.target_train_id)
            .map(|train| train.template_segments.clone())
            .unwrap_or_default();

        Self {
            plan,
            old_orders,
            old_template_segments,
        }
    }
}

impl Command for SetTrainOrderCommand {
    fn redo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        // 更新対象を事前検証し、途中まで適用された状態が残らないようにする。
        for update in &self.plan.segment_orders {
            obj.railway
                .timetables
                .get(&self.plan.timetable_id)
                .and_then(|timetable| timetable.segment_train_orders.get(&update.segment_id))
                .ok_or(CommandError::TargetObjectNotFound)?;
        }

        let timetable = obj
            .railway
            .timetables
            .get_mut(&self.plan.timetable_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        for update in &self.plan.segment_orders {
            let orders = timetable
                .segment_train_orders
                .get_mut(&update.segment_id)
                .ok_or(CommandError::TargetObjectNotFound)?;
            let direction = if update.is_reversed {
                &mut orders.retrograde
            } else {
                &mut orders.prograde
            };
            let index = update.order.min(direction.order.len());
            direction.order.insert(index, self.plan.target_train_id);
        }

        let train = obj
            .railway
            .trains
            .get_mut(&self.plan.target_train_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        train.template_segments = self.plan.template_segments.clone();

        emitter.emit(EmitEventType::TrainOrderChanged, "");
        Ok(())
    }

    fn undo(
        &mut self,
        obj: &mut WeaverailProject,
        emitter: &dyn EventEmitter,
    ) -> Result<(), CommandError> {
        let timetable = obj
            .railway
            .timetables
            .get_mut(&self.plan.timetable_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        for (segment_id, is_reversed, old_order) in &self.old_orders {
            let orders = timetable
                .segment_train_orders
                .get_mut(segment_id)
                .ok_or(CommandError::TargetObjectNotFound)?;
            let direction = if *is_reversed {
                &mut orders.retrograde
            } else {
                &mut orders.prograde
            };
            direction.order = old_order.clone();
        }

        let train = obj
            .railway
            .trains
            .get_mut(&self.plan.target_train_id)
            .ok_or(CommandError::TargetObjectNotFound)?;
        train.template_segments = self.old_template_segments.clone();

        emitter.emit(EmitEventType::TrainOrderChanged, "");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::EmptyEventEmitter;
    use weaverail_model::{
        model::{
            SegmentTrainOrder, SegmentTrainOrders, Timetable, Train, id::WeaverailId,
        },
        train_order::SegmentOrderUpdate,
    };

    #[test]
    fn set_train_order_applies_and_restores_order() {
        let segment_id = LineSegmentId::new(WeaverailId::new(1));
        let target_train_id = weaverail_model::model::TrainId::new(WeaverailId::new(2));
        let other_train_id = weaverail_model::model::TrainId::new(WeaverailId::new(3));
        let timetable_id = weaverail_model::model::TimetableId::new(WeaverailId::new(4));

        let mut project = WeaverailProject::default();
        project
            .railway
            .trains
            .insert(target_train_id, Train::new(target_train_id, timetable_id));
        project
            .railway
            .trains
            .insert(other_train_id, Train::new(other_train_id, timetable_id));

        let mut timetable = Timetable::new(timetable_id, "test");
        timetable.segment_train_orders.insert(
            segment_id,
            SegmentTrainOrders {
                prograde: SegmentTrainOrder {
                    segment_id,
                    is_reversed: false,
                    order: vec![other_train_id],
                    ..Default::default()
                },
                ..Default::default()
            },
        );
        project.railway.timetables.insert(timetable_id, timetable);

        let plan = TrainOrderPlan {
            timetable_id,
            target_train_id,
            segment_orders: vec![SegmentOrderUpdate {
                segment_id,
                is_reversed: false,
                order: 0,
            }],
            template_segments: vec![],
        };
        let mut command = SetTrainOrderCommand::new(&project, plan);
        let emitter = EmptyEventEmitter;

        command.redo(&mut project, &emitter).unwrap();
        assert_eq!(
            project.railway.timetables[&timetable_id].segment_train_orders[&segment_id]
                .prograde
                .order,
            vec![target_train_id, other_train_id]
        );

        command.undo(&mut project, &emitter).unwrap();
        assert_eq!(
            project.railway.timetables[&timetable_id].segment_train_orders[&segment_id]
                .prograde
                .order,
            vec![other_train_id]
        );
    }
}
