import { invoke } from "@tauri-apps/api/core";
import { WeaverailProject } from "../types";
import { StationApi } from "./station";
import { LineApi } from "./line";
import { TrainTypeApi } from "./trainType";
import { TimetableApi } from "./timetable";
import { TemplateTrainApi } from "./templateTrain";

export interface ProjectFileInfo {
  path: string | null;
  version: number;
  saved_version: number;
  dirty: boolean;
}

export interface WeaverailOpsApi {
  getProject(): Promise<WeaverailProject>;
  redo(): Promise<void>;
  undo(): Promise<void>;
  redoable(): Promise<boolean>;
  undoable(): Promise<boolean> ;
  readonly station: StationApi;
  readonly line: LineApi;
  readonly trainType: TrainTypeApi;
  readonly timetable: TimetableApi;
  readonly templateTrain: TemplateTrainApi;
  getProjectFileInfo(): Promise<ProjectFileInfo>;
  newProject(): Promise<ProjectFileInfo>;
  openProject(): Promise<ProjectFileInfo | null>;
  openProjectFolder(): Promise<ProjectFileInfo | null>;
  saveProject(): Promise<ProjectFileInfo>;
  saveProjectAs(): Promise<ProjectFileInfo | null>;
}

/** WeaverailのAPI群を表すオブジェクト */
export class WeaverailOpsApiObject implements WeaverailOpsApi {
  public async getProject(): Promise<WeaverailProject> {
    return await invoke("get_project");
  }
  public async redo(): Promise<void> {
    await invoke("redo");
  }
  public async undo(): Promise<void> {
    await invoke("undo");
  }
  public async redoable(): Promise<boolean> {
    return await invoke("redoable");
  }
  public async undoable(): Promise<boolean> {
    return await invoke("undoable");
  }

  readonly station: StationApi;
  readonly line: LineApi;
  readonly trainType: TrainTypeApi;
  readonly timetable: TimetableApi;
  readonly templateTrain: TemplateTrainApi;

  public async getProjectFileInfo(): Promise<ProjectFileInfo> {
    return await invoke("get_project_file_info");
  }
  public async newProject(): Promise<ProjectFileInfo> {
    return await invoke("new_project");
  }
  public async openProject(): Promise<ProjectFileInfo | null> {
    return await invoke("open_project_dialog");
  }
  public async openProjectFolder(): Promise<ProjectFileInfo | null> {
    return await invoke("open_project_folder_dialog");
  }
  public async saveProject(): Promise<ProjectFileInfo> {
    return await invoke("save_project");
  }
  public async saveProjectAs(): Promise<ProjectFileInfo | null> {
    return await invoke("save_project_as_dialog");
  }

  constructor() {
    this.station = new StationApi();
    this.line = new LineApi();
    this.trainType = new TrainTypeApi();
    this.timetable = new TimetableApi();
    this.templateTrain = new TemplateTrainApi();
  }
}
