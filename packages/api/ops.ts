import { invoke } from "@tauri-apps/api/core";
import { WeaverailProject } from "../types";
import { StationApi } from "./station";
import { LineApi } from "./line";
import { TrainTypeApi } from "./trainType";
import { TimetableApi } from "./timetable";
import { TemplateTrainApi } from "./templateTrain";
import { TrainApi } from "./train";

export interface ProjectFileInfo {
  path: string | null;
  version: number;
  saved_version: number;
  dirty: boolean;
}

export interface DiagnosticDto {
  level: string;
  rule_id: string;
  rule_description: string;
  message: string;
  path: string | null;
}

export interface ValidationReportDto {
  ok: boolean;
  diagnostics: DiagnosticDto[];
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
  readonly train: TrainApi;
  getProjectFileInfo(): Promise<ProjectFileInfo>;
  newProject(): Promise<ProjectFileInfo>;
  openSampleProject(): Promise<ProjectFileInfo>;
  openProject(): Promise<ProjectFileInfo | null>;
  openProjectFolder(): Promise<ProjectFileInfo | null>;
  openProjectPath(path: string): Promise<ProjectFileInfo>;
  saveProject(): Promise<ProjectFileInfo>;
  saveProjectAs(): Promise<ProjectFileInfo | null>;
  validateProject(): Promise<ValidationReportDto>;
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
  readonly train: TrainApi;

  public async getProjectFileInfo(): Promise<ProjectFileInfo> {
    return await invoke("get_project_file_info");
  }
  public async newProject(): Promise<ProjectFileInfo> {
    return await invoke("new_project");
  }
  public async openSampleProject(): Promise<ProjectFileInfo> {
    return await invoke("open_sample_project");
  }
  public async openProject(): Promise<ProjectFileInfo | null> {
    return await invoke("open_project_dialog");
  }
  public async openProjectFolder(): Promise<ProjectFileInfo | null> {
    return await invoke("open_project_folder_dialog");
  }
  public async openProjectPath(path: string): Promise<ProjectFileInfo> {
    return await invoke("open_project_path", { path });
  }
  public async saveProject(): Promise<ProjectFileInfo> {
    return await invoke("save_project");
  }
  public async saveProjectAs(): Promise<ProjectFileInfo | null> {
    return await invoke("save_project_as_dialog");
  }
  public async validateProject(): Promise<ValidationReportDto> {
    return await invoke("validate_project");
  }

  constructor() {
    this.station = new StationApi();
    this.line = new LineApi();
    this.trainType = new TrainTypeApi();
    this.timetable = new TimetableApi();
    this.templateTrain = new TemplateTrainApi();
    this.train = new TrainApi();
  }
}
