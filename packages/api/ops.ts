import { invoke } from "@tauri-apps/api/core";
import { WeaverailProject } from "../types";
import { StationApi } from "./station";
import { LineApi } from "./line";
import { TrainTypeApi } from "./trainType";
import { TimetableApi } from "./timetable";
import { TemplateTrainApi } from "./templateTrain";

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

	constructor() {
		this.station = new StationApi();
		this.line = new LineApi();
		this.trainType = new TrainTypeApi();
		this.timetable = new TimetableApi();
		this.templateTrain = new TemplateTrainApi();
	}
}
