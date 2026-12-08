import { invoke } from "@tauri-apps/api/core";
import {
  TemplateTrain,
  TemplateTrainId,
  TemplateTrainSection,
  TemplateTrainSegment,
  TemplateTrainSegmentId,
  TemplateTrainStation,
  TemplateTrainStationId,
} from "@weaverail/types";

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

  public async newTemplateTrainSegmentId(): Promise<TemplateTrainSegmentId> {
    return await invoke("new_template_train_segment_id");
  }
  public async newTemplateTrainStationId(): Promise<TemplateTrainStationId> {
    return await invoke("new_template_train_station_id");
  }
  public async addTemplateTrainSegment(
    templateTrainId: TemplateTrainId,
    segment: TemplateTrainSegment,
    station: TemplateTrainStation,
  ): Promise<void> {
    return await invoke("add_template_train_segment", { templateTrainId, segment, station });
  }
  public async pushFrontTemplateTrainSegment(
    templateTrainId: TemplateTrainId,
    segment: TemplateTrainSegment,
    station: TemplateTrainStation,
  ): Promise<void> {
    return await invoke("push_front_template_train_segment", { templateTrainId, segment, station });
  }
  public async popFrontTemplateTrainSegment(templateTrainId: TemplateTrainId): Promise<void> {
    return await invoke("pop_front_template_train_segment", { templateTrainId });
  }
  public async popBackTemplateTrainSegment(templateTrainId: TemplateTrainId): Promise<void> {
    return await invoke("pop_back_template_train_segment", { templateTrainId });
  }
  public async updateTemplateTrainStartStation(
    templateTrainId: TemplateTrainId,
    station: TemplateTrainStation,
  ): Promise<void> {
    return await invoke("update_template_train_start_station", { templateTrainId, station });
  }
  public async updateTemplateTrainSection(
    templateTrainId: TemplateTrainId,
    index: number,
    section: TemplateTrainSection,
  ): Promise<void> {
    return await invoke("update_template_train_section", { templateTrainId, index, section });
  }
  public async replaceTemplateTrainSegment(
    templateTrainId: TemplateTrainId,
    targetSegmentId: TemplateTrainSegmentId,
    replacement: TemplateTrainSection,
  ): Promise<void> {
    return await invoke("replace_template_train_segment", { templateTrainId, targetSegmentId, replacement });
  }
}
