import { invoke } from "@tauri-apps/api/core";
import { Line, LineId, LineSegment, LineSegmentId, SegmentRef } from "@weaverail/types";

export class LineApi {
  public async newLineId(): Promise<LineId> {
    return await invoke("new_line_id");
  }
  public async newLineSegmentId(): Promise<LineSegmentId> {
    return await invoke("new_line_segment_id");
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
  public async addLineSegment(segment: LineSegment): Promise<void> {
    return await invoke("add_line_segment", { segment });
  }
  public async pushBackLineSegment(lineId: LineId, segmentId: LineSegmentId, isReversed: boolean): Promise<void> {
    return await invoke("push_back_line_segment", { lineId, segmentId, isReversed });
  }
  public async pushFrontLineSegment(lineId: LineId, segmentId: LineSegmentId, isReversed: boolean): Promise<void> {
    return await invoke("push_front_line_segment", { lineId, segmentId, isReversed });
  }
  public async popBackLineSegment(lineId: LineId): Promise<void> {
    return await invoke("pop_back_line_segment", { lineId });
  }
  public async popFrontLineSegment(lineId: LineId): Promise<void> {
    return await invoke("pop_front_line_segment", { lineId });
  }
  public async replaceLineSegment(lineId: LineId, targetSegmentId: LineSegmentId, replacements: SegmentRef[]): Promise<void> {
    return await invoke("replace_line_segment", { lineId, targetSegmentId, replacements });
  }
}
