import { invoke } from "@tauri-apps/api/core";
import { TrainType, TrainTypeId } from "@weaverail/types";

export class TrainTypeApi {
  public async newTrainTypeId(): Promise<TrainTypeId> {
    return await invoke("new_train_type_id");
  }
  public async addTrainType(trainType: TrainType): Promise<void> {
    return await invoke("add_train_type", { trainType });
  }
  public async removeTrainType(trainTypeId: TrainTypeId): Promise<void> {
    return await invoke("remove_train_type", { trainTypeId });
  }
  public async renameTrainType(trainTypeId: TrainTypeId, name: string): Promise<void> {
    return await invoke("rename_train_type", { trainTypeId, name });
  }
}
