import { invoke } from "@tauri-apps/api/core";
import { TemplateSegment, Time, TimetableId, Train, TrainId } from "@weaverail/types";

export class TrainApi {
  public async newTrainId(): Promise<TrainId> {
    return await invoke("new_train_id");
  }
  public async addTrain(timetableId: TimetableId, train: Train): Promise<void> {
    return await invoke("add_train", { timetableId, train });
  }
  public async removeTrain(trainId: TrainId): Promise<void> {
    return await invoke("remove_train", { trainId });
  }
  public async renameTrain(trainId: TrainId, name: string): Promise<void> {
    return await invoke("rename_train", { trainId, name });
  }
  public async changeDepartureTime(trainId: TrainId, newDepartureTime: Time): Promise<void> {
    return await invoke("change_train_departure_time", { trainId, newDepartureTime });
  }
  public async replaceTemplateSegments(trainId: TrainId, templateSegments: TemplateSegment[]): Promise<void> {
    return await invoke("replace_train_template_segments", { trainId, templateSegments });
  }
}
