import { invoke } from "@tauri-apps/api/core";
import { TemplateTrain, TemplateTrainId } from "@weaverail/types";

export class TemplateTrainApi {
  public async newTemplateTrainId(): Promise<TemplateTrainId> {
    return await invoke("new_template_train_id");
  }
  public async addTemplateTrain(templateTrain: TemplateTrain): Promise<void> {
    return await invoke("add_template_train", { templateTrain });
  }
  public async removeTemplateTrain(templateTrainId: TemplateTrainId): Promise<void> {
    return await invoke("remove_template_train", { templateTrainId });
  }
  public async renameTemplateTrain(templateTrainId: TemplateTrainId, name: string): Promise<void> {
    return await invoke("rename_template_train", { templateTrainId, name });
  }
}
