import { invoke } from "@tauri-apps/api/core";
import { Timetable, TimetableId } from "@weaverail/types";

export class TimetableApi {
  public async newTimetableId(): Promise<TimetableId> {
    return await invoke("new_timetable_id");
  }
  public async addTimetable(timetable: Timetable): Promise<void> {
    return await invoke("add_timetable", { timetable });
  }
  public async removeTimetable(timetableId: TimetableId): Promise<void> {
    return await invoke("remove_timetable", { timetableId });
  }
  public async renameTimetable(timetableId: TimetableId, name: string): Promise<void> {
    return await invoke("rename_timetable", { timetableId, name });
  }
}
