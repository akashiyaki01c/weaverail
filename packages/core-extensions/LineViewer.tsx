import { useCallback, useEffect, useMemo, useState } from "react";
import { Button, Group, NativeSelect, Stack, Table, Text, TextInput } from "@mantine/core";
import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "@weaverail/api";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useSelection } from "../app/src/SelectionContext";
import { useProjectEvents } from "../app/src/useProjectEvents";
import type { Line, LineSegment, Station } from "@weaverail/types";
import { EmptyMessage } from "./EmptyMessage";

export function LineViewer() {
  const { manager } = useExtensionManager();
  const { selection, selectLine, clearSelection } = useSelection();
  const [lines, setLines] = useState<Record<string, Line>>({});
  const [segments, setSegments] = useState<Record<string, LineSegment>>({});
  const [stations, setStations] = useState<Record<string, Station>>({});
  const [newLineName, setNewLineName] = useState("");
  const [editingLineId, setEditingLineId] = useState<string | null>(null);
  const [editingLineName, setEditingLineName] = useState("");
  const [selectedLineId, setSelectedLineId] = useState("");
  const [startStationId, setStartStationId] = useState("");
  const [endStationId, setEndStationId] = useState("");
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    const [nextLines, nextSegments, nextStations] = await Promise.all([
      manager.api.data.getLines(),
      manager.api.data.getSegments(),
      manager.api.data.getStations(),
    ]);
    setLines(nextLines);
    setSegments(nextSegments);
    setStations(nextStations);
    const lineIds = Object.keys(nextLines);
    setSelectedLineId((current) => (current && lineIds.includes(current) ? current : lineIds[0] ?? ""));
    const stationIds = Object.keys(nextStations);
    setStartStationId((current) => (current && stationIds.includes(current) ? current : stationIds[0] ?? ""));
    setEndStationId((current) => (current && stationIds.includes(current) ? current : stationIds[1] ?? stationIds[0] ?? ""));
  }, [manager]);

  useEffect(() => { void reload(); }, [reload]);
  useProjectEvents(() => { void reload(); });

  useEffect(() => {
    if (selection?.kind === "line") setSelectedLineId(selection.id);
  }, [selection]);

  const selectedLine = selectedLineId ? lines[selectedLineId] : undefined;

  const addLine = async () => {
    const name = newLineName.trim();
    if (!name) return;
    try {
      setError(null);
      const id = await manager.api.ops.line.newLineId();
      await manager.api.ops.line.addLine({ id, name, segments: [], properties: {} } as Line);
      setNewLineName("");
      await reload();
      selectLine(id, name);
      setSelectedLineId(id);
    } catch (e) {
      setError(String(e));
    }
  };

  const renameLine = async (lineId: string) => {
    const name = editingLineName.trim();
    if (!name) return;
    try {
      setError(null);
      await manager.api.ops.line.renameLine(lineId, name);
      setEditingLineId(null);
      selectLine(lineId, name);
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const removeLine = async (lineId: string) => {
    try {
      setError(null);
      await manager.api.ops.line.removeLine(lineId);
      if (selection?.kind === "line" && selection.id === lineId) clearSelection();
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const stationName = (stationId: string) => stations[stationId]?.name ?? stationId;
  const stationOptions = useMemo(
    () => Object.values(stations).map((s) => ({ value: s.id, label: s.name || s.id })),
    [stations],
  );

  const appendSegmentOptions = useMemo(() => {
    if (!selectedLine) return [] as Array<{ value: string; label: string; isReversed: boolean; segmentId: string }>;
    const refs = selectedLine.segments;
    let lastStationId: string | null = null;
    if (refs.length === 0) {
      lastStationId = null;
    } else {
      const lastRef = refs[refs.length - 1];
      const lastSeg = segments[lastRef.segment_id];
      if (lastSeg) lastStationId = lastRef.is_reversed ? lastSeg.start_station : lastSeg.end_station;
    }
    return Object.values(segments)
      .flatMap((seg) => {
        const start = stationName(seg.start_station);
        const end = stationName(seg.end_station);
        const items: Array<{ value: string; label: string; isReversed: boolean; segmentId: string }> = [];
        if (!lastStationId || seg.start_station === lastStationId) {
          items.push({ value: `${seg.id}:f`, label: `${start} → ${end}`, isReversed: false, segmentId: seg.id });
        }
        if (!lastStationId || seg.end_station === lastStationId) {
          items.push({ value: `${seg.id}:r`, label: `${end} → ${start}`, isReversed: true, segmentId: seg.id });
        }
        return items;
      })
      .sort((a, b) => a.label.localeCompare(b.label, "ja"));
  }, [selectedLine, segments, stations]);

  const prependSegmentOptions = useMemo(() => {
    if (!selectedLine) return [] as Array<{ value: string; label: string; isReversed: boolean; segmentId: string }>;
    const refs = selectedLine.segments;
    let firstStationId: string | null = null;
    if (refs.length === 0) {
      firstStationId = null;
    } else {
      const firstRef = refs[0];
      const firstSeg = segments[firstRef.segment_id];
      if (firstSeg) firstStationId = firstRef.is_reversed ? firstSeg.end_station : firstSeg.start_station;
    }
    return Object.values(segments)
      .flatMap((seg) => {
        const start = stationName(seg.start_station);
        const end = stationName(seg.end_station);
        const items: Array<{ value: string; label: string; isReversed: boolean; segmentId: string }> = [];
        if (!firstStationId || seg.end_station === firstStationId) {
          items.push({ value: `${seg.id}:f`, label: `${start} → ${end}`, isReversed: false, segmentId: seg.id });
        }
        if (!firstStationId || seg.start_station === firstStationId) {
          items.push({ value: `${seg.id}:r`, label: `${end} → ${start}`, isReversed: true, segmentId: seg.id });
        }
        return items;
      })
      .sort((a, b) => a.label.localeCompare(b.label, "ja"));
  }, [selectedLine, segments, stations]);

  const replaceTargetOptions = useMemo(() => {
    if (!selectedLine) return [] as Array<{ value: string; label: string; segmentId: string }>;
    return selectedLine.segments.map((ref, index) => {
      const seg = segments[ref.segment_id];
      const start = seg ? stationName(seg.start_station) : "?";
      const end = seg ? stationName(seg.end_station) : "?";
      const label = ref.is_reversed ? `${index + 1}: ${end} → ${start}` : `${index + 1}: ${start} → ${end}`;
      return { value: `${index}:${ref.segment_id}`, label, segmentId: ref.segment_id };
    });
  }, [selectedLine, segments, stations]);

  const replaceWithOptions = useMemo(() => {
    return Object.values(segments)
      .flatMap((seg) => {
        const start = stationName(seg.start_station);
        const end = stationName(seg.end_station);
        return [
          { value: `${seg.id}:f`, label: `${start} → ${end}` },
          { value: `${seg.id}:r`, label: `${end} → ${start}` },
        ];
      })
      .sort((a, b) => a.label.localeCompare(b.label, "ja"));
  }, [segments, stations]);

  const [selectedAppendSegmentOption, setSelectedAppendSegmentOption] = useState("");
  const [selectedPrependSegmentOption, setSelectedPrependSegmentOption] = useState("");
  const [replaceTargetValue, setReplaceTargetValue] = useState("");
  const [replaceWithValue, setReplaceWithValue] = useState("");
  useEffect(() => {
    setSelectedAppendSegmentOption((current) => (appendSegmentOptions.some((o) => o.value === current) ? current : appendSegmentOptions[0]?.value ?? ""));
  }, [appendSegmentOptions]);
  useEffect(() => {
    setSelectedPrependSegmentOption((current) => (prependSegmentOptions.some((o) => o.value === current) ? current : prependSegmentOptions[0]?.value ?? ""));
  }, [prependSegmentOptions]);
  useEffect(() => {
    setReplaceTargetValue((current) => (replaceTargetOptions.some((o) => o.value === current) ? current : replaceTargetOptions[0]?.value ?? ""));
  }, [replaceTargetOptions]);
  useEffect(() => {
    setReplaceWithValue((current) => (replaceWithOptions.some((o) => o.value === current) ? current : replaceWithOptions[0]?.value ?? ""));
  }, [replaceWithOptions]);

  const addSegmentToLine = async () => {
    if (!selectedLineId || !startStationId || !endStationId) return;
    if (startStationId === endStationId) {
      setError("開始駅と終了駅は異なる駅を選んでください。");
      return;
    }
    try {
      setError(null);
      const segmentId = await manager.api.ops.line.newLineSegmentId();
      await manager.api.ops.line.addLineSegment({
        id: segmentId,
        start_station: startStationId,
        end_station: endStationId,
        properties: {},
      } as LineSegment);
      // push in a direction that matches current line end when possible
      const line = lines[selectedLineId];
      const refs = line?.segments ?? [];
      let isReversed = false;
      if (refs.length > 0) {
        const lastRef = refs[refs.length - 1];
        const lastSeg = segments[lastRef.segment_id];
        const lastStationId = lastSeg ? (lastRef.is_reversed ? lastSeg.start_station : lastSeg.end_station) : null;
        if (lastStationId === startStationId) {
          isReversed = false;
        } else if (lastStationId === endStationId) {
          isReversed = true;
        } else {
          throw new Error("新しい駅間が路線末尾に接続しません。先頭/末尾に接続する駅を選んでください。");
        }
      }
      await manager.api.ops.line.pushBackLineSegment(selectedLineId, segmentId, isReversed);
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const pushExistingSegment = async () => {
    if (!selectedLineId || !selectedAppendSegmentOption) return;
    const opt = appendSegmentOptions.find((o) => o.value === selectedAppendSegmentOption);
    if (!opt) return;
    try {
      setError(null);
      await manager.api.ops.line.pushBackLineSegment(selectedLineId, opt.segmentId, opt.isReversed);
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const pushExistingSegmentFront = async () => {
    if (!selectedLineId || !selectedPrependSegmentOption) return;
    const opt = prependSegmentOptions.find((o) => o.value === selectedPrependSegmentOption);
    if (!opt) return;
    try {
      setError(null);
      await manager.api.ops.line.pushFrontLineSegment(selectedLineId, opt.segmentId, opt.isReversed);
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const popBack = async () => {
    if (!selectedLineId) return;
    try { setError(null); await manager.api.ops.line.popBackLineSegment(selectedLineId); await reload(); }
    catch (e) { setError(String(e)); }
  };
  const popFront = async () => {
    if (!selectedLineId) return;
    try { setError(null); await manager.api.ops.line.popFrontLineSegment(selectedLineId); await reload(); }
    catch (e) { setError(String(e)); }
  };

  const replaceSegment = async () => {
    if (!selectedLineId || !replaceTargetValue || !replaceWithValue) return;
    const target = replaceTargetOptions.find((o) => o.value === replaceTargetValue);
    const replacement = replaceWithValue;
    if (!target) return;
    const [segmentId, dir] = replacement.split(":");
    try {
      setError(null);
      await manager.api.ops.line.replaceLineSegment(selectedLineId, target.segmentId, [
        { segment_id: segmentId, is_reversed: dir === "r" },
      ]);
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const values = Object.values(lines);
  const lineOptions = values.map((l) => ({ value: l.id, label: l.name || l.id }));

  return (
    <Stack>
      <Group>
        <TextInput
          label="路線名"
          placeholder="路線名"
          value={newLineName}
          onChange={(event) => setNewLineName(event.currentTarget.value)}
          onKeyDown={(event) => { if (event.key === "Enter") void addLine(); }}
        />
        <Button onClick={() => void addLine()}>路線を追加</Button>
      </Group>
      {error && <div style={{ color: "crimson", whiteSpace: "pre-wrap" }}>{error}</div>}
      <Table>
        <Table.Thead>
          <Table.Tr>
            <Table.Th>路線名</Table.Th>
            <Table.Th>ID</Table.Th>
            <Table.Th>駅間数</Table.Th>
            <Table.Th>操作</Table.Th>
          </Table.Tr>
        </Table.Thead>
        <Table.Tbody>
          {values.map((line) => (
            <Table.Tr key={line.id} bg={selection?.kind === "line" && selection.id === line.id ? "var(--mantine-color-blue-light)" : undefined}>
              <Table.Td>
                {editingLineId === line.id ? (
                  <Group gap="xs">
                    <TextInput value={editingLineName} onChange={(e) => setEditingLineName(e.currentTarget.value)} onKeyDown={(e)=>{if(e.key==='Enter') void renameLine(line.id);}} size="xs" />
                    <Button size="xs" onClick={() => void renameLine(line.id)}>保存</Button>
                    <Button size="xs" variant="subtle" onClick={() => setEditingLineId(null)}>取消</Button>
                  </Group>
                ) : (
                  <Button variant="subtle" size="compact-xs" onClick={() => { setEditingLineId(line.id); setEditingLineName(line.name); setSelectedLineId(line.id); selectLine(line.id, line.name); }}>
                    {line.name}
                  </Button>
                )}
              </Table.Td>
              <Table.Td>{line.id}</Table.Td>
              <Table.Td>{line.segments.length}</Table.Td>
              <Table.Td>
                <Button size="xs" color="red" variant="subtle" onClick={() => void removeLine(line.id)}>削除</Button>
              </Table.Td>
            </Table.Tr>
          ))}
        </Table.Tbody>
      </Table>
      {values.length === 0 && <EmptyMessage text="路線がありません。" />}

      <Stack gap="xs" mt="md">
        <Text fw={600}>駅間編集</Text>
        <NativeSelect label="対象路線" data={lineOptions.length ? lineOptions : [{ value: "", label: "(路線なし)" }]} value={selectedLineId} onChange={(e) => { setSelectedLineId(e.currentTarget.value); const line = lines[e.currentTarget.value]; if (line) selectLine(line.id, line.name); }} />
        <Group align="end">
          <NativeSelect label="開始駅" data={stationOptions.length ? stationOptions : [{ value: "", label: "(駅なし)" }]} value={startStationId} onChange={(e) => setStartStationId(e.currentTarget.value)} />
          <NativeSelect label="終了駅" data={stationOptions.length ? stationOptions : [{ value: "", label: "(駅なし)" }]} value={endStationId} onChange={(e) => setEndStationId(e.currentTarget.value)} />
          <Button onClick={() => void addSegmentToLine()} disabled={!selectedLineId || !startStationId || !endStationId}>駅間を作成して末尾に追加</Button>
        </Group>
        <Group align="end">
          <NativeSelect label="既存駅間を末尾に追加" data={appendSegmentOptions.length ? appendSegmentOptions.map(({ value, label }) => ({ value, label })) : [{ value: "", label: "(接続可能な駅間なし)" }]} value={selectedAppendSegmentOption} onChange={(e) => setSelectedAppendSegmentOption(e.currentTarget.value)} />
          <Button onClick={() => void pushExistingSegment()} disabled={!selectedLineId || !selectedAppendSegmentOption}>末尾に追加</Button>
          <Button variant="light" onClick={() => void popBack()} disabled={!selectedLineId || (selectedLine?.segments.length ?? 0) === 0}>末尾を削除</Button>
        </Group>
        <Group align="end">
          <NativeSelect label="既存駅間を先頭に追加" data={prependSegmentOptions.length ? prependSegmentOptions.map(({ value, label }) => ({ value, label })) : [{ value: "", label: "(接続可能な駅間なし)" }]} value={selectedPrependSegmentOption} onChange={(e) => setSelectedPrependSegmentOption(e.currentTarget.value)} />
          <Button onClick={() => void pushExistingSegmentFront()} disabled={!selectedLineId || !selectedPrependSegmentOption}>先頭に追加</Button>
          <Button variant="light" onClick={() => void popFront()} disabled={!selectedLineId || (selectedLine?.segments.length ?? 0) === 0}>先頭を削除</Button>
        </Group>
        <Group align="end">
          <NativeSelect label="置換対象（路線内）" data={replaceTargetOptions.length ? replaceTargetOptions.map(({ value, label }) => ({ value, label })) : [{ value: "", label: "(駅間なし)" }]} value={replaceTargetValue} onChange={(e) => setReplaceTargetValue(e.currentTarget.value)} />
          <NativeSelect label="置換後の駅間" data={replaceWithOptions.length ? replaceWithOptions : [{ value: "", label: "(駅間なし)" }]} value={replaceWithValue} onChange={(e) => setReplaceWithValue(e.currentTarget.value)} />
          <Button onClick={() => void replaceSegment()} disabled={!selectedLineId || !replaceTargetValue || !replaceWithValue}>駅間を置換</Button>
        </Group>
      </Stack>
    </Stack>
  );
}

export class LineViewerExtension implements WeaverailExtension {
  id = "weaverail.core.line-viewer";
  metadata = { name: "路線一覧", description: "" };
  activate(api: WeaverailApi) {
    api.ui.registerPanel({
      id: "weaverail.line-viewer.main-panel",
      label: "路線",
      slot: "main",
      render: () => <LineViewer />,
    });
  }
  deactivate(): void {}
}
