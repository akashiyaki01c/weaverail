import { invoke } from "@tauri-apps/api/core";
import { Line, LineId } from "@weaverail/types";

export class LineApi {
  public async newLineId(): Promise<LineId> {
    return await invoke("new_line_id");
  }
  public async addLine(line: Line): Promise<void> {
    return await invoke("add_line", { line });
  }
  public async removeLine(lineId: LineId): Promise<void> {
    return await invoke("remove_line", { lineId });
  }
  public async renameLine(lineId: LineId, name: string): Promise<void> {
    return await invoke("rename_line", { lineId, name });
  }
}
