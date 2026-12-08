import { useCallback, useEffect, useState } from "react";
import { Button, Group, NativeSelect, Stack, Table, TextInput } from "@mantine/core";
import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "@weaverail/api";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useSelection } from "../app/src/SelectionContext";
import { useProjectEvents } from "../app/src/useProjectEvents";
import type { Station, TemplateTrain, Time, Timetable, Train } from "@weaverail/types";
import { EmptyMessage } from "./EmptyMessage";

function formatTime(seconds: number): string {
  const s = ((seconds % 86400) + 86400) % 86400;
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(sec).padStart(2, "0")}`;
}

function parseTime(value: string): Time | null {
  const m = value.trim().match(/^(\d{1,2}):(\d{2})(?::(\d{2}))?$/);
  if (!m) return null;
  const h = Number(m[1]);
  const min = Number(m[2]);
  const sec = Number(m[3] ?? "0");
  if (h > 47 || min > 59 || sec > 59) return null;
  return h * 3600 + min * 60 + sec;
}

export function TrainViewer() {
  const { manager } = useExtensionManager();
  const { selection, selectTrain, clearSelection } = useSelection();
  const [trains, setTrains] = useState<Record<string, Train>>({});
  const [timetables, setTimetables] = useState<Record<string, Timetable>>({});
  const [templateTrains, setTemplateTrains] = useState<Record<string, TemplateTrain>>({});
  const [stations, setStations] = useState<Record<string, Station>>({});
  const [newName, setNewName] = useState("");
  const [timetableId, setTimetableId] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingName, setEditingName] = useState("");
  const [editingDepartureId, setEditingDepartureId] = useState<string | null>(null);
  const [editingDepartureTime, setEditingDepartureTime] = useState("");
  const [editingSegmentsId, setEditingSegmentsId] = useState<string | null>(null);
  const [segmentDrafts, setSegmentDrafts] = useState<Array<{ template_train_id: string; start_station_id: string; end_station_id: string }>>([]);
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    const [nextTrains, nextTimetables, nextTemplateTrains, nextStations] = await Promise.all([
      manager.api.data.getTrains(),
      manager.api.data.getTimetables(),
      manager.api.data.getTemplateTrains(),
      manager.api.data.getStations(),
    ]);
    setTrains(nextTrains);
    setTimetables(nextTimetables);
    setTemplateTrains(nextTemplateTrains);
    setStations(nextStations);
    const ids = Object.keys(nextTimetables);
    setTimetableId((current) => (current && ids.includes(current) ? current : ids[0] ?? ""));
  }, [manager]);

  useEffect(() => { void reload(); }, [reload]);
  useProjectEvents(() => { void reload(); });

  useEffect(() => {
    if (selection?.kind === "timetable") setTimetableId(selection.id);
  }, [selection]);

  const add = async () => {
    const name = newName.trim();
    if (!name || !timetableId) return;
    try {
      setError(null);
      const id = await manager.api.ops.train.newTrainId();
      await manager.api.ops.train.addTrain(timetableId, {
        id,
        name,
        timetable_id: timetableId,
        template_segments: [],
        start_departure_time: 0,
        properties: {},
      } as unknown as Train);
      setNewName("");
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const rename = async (id: string) => {
    const name = editingName.trim();
    if (!name) return;
    try {
      setError(null);
      await manager.api.ops.train.renameTrain(id, name);
      setEditingId(null);
      selectTrain(id, name);
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const changeDepartureTime = async (id: string) => {
    const parsed = parseTime(editingDepartureTime);
    if (parsed === null) {
      setError("始発時刻は HH:MM または HH:MM:SS 形式で入力してください。");
      return;
    }
    try {
      setError(null);
      await manager.api.ops.train.changeDepartureTime(id, parsed);
      setEditingDepartureId(null);
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const remove = async (id: string) => {
    try {
      setError(null);
      await manager.api.ops.train.removeTrain(id);
      if (selection?.kind === "train" && selection.id === id) clearSelection();
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const startEditSegments = (train: Train) => {
    setEditingSegmentsId(train.id);
    setSegmentDrafts(train.template_segments.map((s) => ({
      template_train_id: s.template_train_id,
      start_station_id: s.start_station_id,
      end_station_id: s.end_station_id,
    })));
    selectTrain(train.id, train.name);
  };

  const updateDraft = (index: number, patch: Partial<{ template_train_id: string; start_station_id: string; end_station_id: string }>) => {
    setSegmentDrafts((prev) => prev.map((row, i) => {
      if (i !== index) return row;
      const next = { ...row, ...patch };
      if (patch.template_train_id && patch.template_train_id !== row.template_train_id) {
        const opts = stationOptionsForTemplate(patch.template_train_id).map((o) => o.value);
        if (next.start_station_id && !opts.includes(next.start_station_id)) next.start_station_id = "";
        if (next.end_station_id && !opts.includes(next.end_station_id)) next.end_station_id = "";
        if (!next.start_station_id && opts[0]) next.start_station_id = opts[0];
        if (!next.end_station_id && opts.length > 0) next.end_station_id = opts[opts.length - 1];
      }
      return next;
    }));
  };

  const addDraftRow = () => {
    const defaultTemplate = segmentDrafts[segmentDrafts.length - 1]?.template_train_id || Object.keys(templateTrains)[0] || "";
    const opts = stationOptionsForTemplate(defaultTemplate).map((o) => o.value);
    setSegmentDrafts((prev) => [...prev, {
      template_train_id: defaultTemplate,
      start_station_id: opts[0] ?? "",
      end_station_id: opts[opts.length - 1] ?? "",
    }]);
  };

  const removeDraftRow = (index: number) => {
    setSegmentDrafts((prev) => prev.filter((_, i) => i !== index));
  };

  const moveDraftRow = (index: number, to: number) => {
    setSegmentDrafts((prev) => {
      if (to < 0 || to >= prev.length) return prev;
      const next = [...prev];
      const [item] = next.splice(index, 1);
      next.splice(to, 0, item);
      return next;
    });
  };

  const saveSegments = async (train: Train) => {
    if (segmentDrafts.some((d) => !d.template_train_id || !d.start_station_id || !d.end_station_id)) {
      setError("各行のテンプレート列車・開始駅・終了駅を選択してください。");
      return;
    }
    try {
      setError(null);
      await manager.api.ops.train.replaceTemplateSegments(train.id, segmentDrafts);
      setEditingSegmentsId(null);
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const clearSegments = async (train: Train) => {
    try {
      setError(null);
      await manager.api.ops.train.replaceTemplateSegments(train.id, []);
      setEditingSegmentsId(null);
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const values = Object.values(trains);
  const timetableOptions = Object.values(timetables).map((t) => ({ value: t.id, label: t.name || t.id }));
  const templateTrainOptions = Object.values(templateTrains).map((t) => ({ value: t.id, label: t.name || t.id }));
  const stationOptions = Object.values(stations).map((s) => ({ value: s.id, label: s.name || s.id }));
  const stationName = (id: string) => stations[id]?.name ?? id;
  const stationOptionsForTemplate = (templateTrainId: string) => {
    const tt = templateTrains[templateTrainId];
    if (!tt) return stationOptions;
    const ids = [tt.start_station?.station_id, ...tt.segments.map((s) => s.station.station_id)].filter((v): v is string => !!v);
    const uniq = Array.from(new Set(ids));
    const opts = uniq.map((id) => ({ value: id, label: stationName(id) }));
    return opts.length > 0 ? opts : stationOptions;
  };

  return (
    <Stack>
      <Group align="end">
        <TextInput label="列車名" placeholder="列車名" value={newName} onChange={(e) => setNewName(e.currentTarget.value)} onKeyDown={(e)=>{if(e.key==='Enter') void add();}} />
        <NativeSelect label="時刻表" data={timetableOptions.length ? timetableOptions : [{ value: "", label: "(時刻表なし)" }]} value={timetableId} onChange={(e) => setTimetableId(e.currentTarget.value)} />
        <Button onClick={() => void add()} disabled={!timetableId}>列車を追加</Button>
      </Group>
      {error && <div style={{ color: "crimson" }}>{error}</div>}
      <Table>
        <Table.Thead>
          <Table.Tr>
            <Table.Th>列車名</Table.Th>
            <Table.Th>始発時刻</Table.Th>
            <Table.Th>時刻表</Table.Th>
            <Table.Th>ID</Table.Th>
            <Table.Th>操作</Table.Th>
          </Table.Tr>
        </Table.Thead>
        <Table.Tbody>
          {values.map((train) => (
            <Table.Tr key={train.id} bg={selection?.kind === "train" && selection.id === train.id ? "var(--mantine-color-blue-light)" : undefined}>
              <Table.Td>
                {editingId === train.id ? (
                  <Group gap="xs">
                    <TextInput value={editingName} onChange={(e)=>setEditingName(e.currentTarget.value)} onKeyDown={(e)=>{if(e.key==='Enter') void rename(train.id);}} size="xs" />
                    <Button size="xs" onClick={() => void rename(train.id)}>保存</Button>
                    <Button size="xs" variant="subtle" onClick={() => setEditingId(null)}>取消</Button>
                  </Group>
                ) : (
                  <Button variant="subtle" size="compact-xs" onClick={() => { setEditingId(train.id); setEditingName(train.name); selectTrain(train.id, train.name); }}>
                    {train.name || "(無名)"}
                  </Button>
                )}
              </Table.Td>
              <Table.Td>
                {editingDepartureId === train.id ? (
                  <Group gap="xs">
                    <TextInput
                      value={editingDepartureTime}
                      onChange={(e) => setEditingDepartureTime(e.currentTarget.value)}
                      onKeyDown={(e) => { if (e.key === "Enter") void changeDepartureTime(train.id); }}
                      size="xs"
                      placeholder="HH:MM:SS"
                      w={110}
                    />
                    <Button size="xs" onClick={() => void changeDepartureTime(train.id)}>保存</Button>
                    <Button size="xs" variant="subtle" onClick={() => setEditingDepartureId(null)}>取消</Button>
                  </Group>
                ) : (
                  <Button
                    variant="subtle"
                    size="compact-xs"
                    onClick={() => {
                      setEditingDepartureId(train.id);
                      setEditingDepartureTime(formatTime(train.start_departure_time));
                      selectTrain(train.id, train.name);
                    }}
                  >
                    {formatTime(train.start_departure_time)}
                  </Button>
                )}
              </Table.Td>
              <Table.Td>{timetables[train.timetable_id]?.name ?? train.timetable_id}</Table.Td>
              <Table.Td>{train.id}</Table.Td>
              <Table.Td>
                <Group gap="xs">
                  <Button size="xs" variant="subtle" onClick={() => startEditSegments(train)}>区間編集</Button>
                  <Button size="xs" color="red" variant="subtle" onClick={() => void remove(train.id)}>削除</Button>
                </Group>
              </Table.Td>
            </Table.Tr>
          ))}
        </Table.Tbody>
      </Table>
      {values.length === 0 && <EmptyMessage text="列車がありません。" />}

      {editingSegmentsId && trains[editingSegmentsId] && (
        <Stack gap="xs" mt="md">
          <div style={{ fontWeight: 600 }}>運行区間（テンプレート参照）: {trains[editingSegmentsId].name || trains[editingSegmentsId].id}</div>
          {segmentDrafts.map((draft, index) => {
            const rowStationOptions = stationOptionsForTemplate(draft.template_train_id);
            return (
            <Group key={index} align="end">
              <NativeSelect label={index === 0 ? "テンプレート列車" : undefined} data={templateTrainOptions.length ? [{ value: "", label: "(選択)" }, ...templateTrainOptions] : [{ value: "", label: "(テンプレート列車なし)" }]} value={draft.template_train_id} onChange={(e) => updateDraft(index, { template_train_id: e.currentTarget.value })} />
              <NativeSelect label={index === 0 ? "開始駅" : undefined} data={rowStationOptions.length ? [{ value: "", label: "(選択)" }, ...rowStationOptions] : [{ value: "", label: "(駅なし)" }]} value={draft.start_station_id} onChange={(e) => updateDraft(index, { start_station_id: e.currentTarget.value })} />
              <NativeSelect label={index === 0 ? "終了駅" : undefined} data={rowStationOptions.length ? [{ value: "", label: "(選択)" }, ...rowStationOptions] : [{ value: "", label: "(駅なし)" }]} value={draft.end_station_id} onChange={(e) => updateDraft(index, { end_station_id: e.currentTarget.value })} />
              <Group gap={4}>
                <Button size="xs" variant="subtle" onClick={() => moveDraftRow(index, index - 1)} disabled={index === 0}>上へ</Button>
                <Button size="xs" variant="subtle" onClick={() => moveDraftRow(index, index + 1)} disabled={index === segmentDrafts.length - 1}>下へ</Button>
                <Button size="xs" color="red" variant="subtle" onClick={() => removeDraftRow(index)}>削除</Button>
              </Group>
            </Group>
            );
          })}
          <Group>
            <Button size="xs" variant="light" onClick={addDraftRow} disabled={templateTrainOptions.length === 0}>区間を追加</Button>
            <Button size="xs" onClick={() => void saveSegments(trains[editingSegmentsId])}>保存</Button>
            <Button size="xs" variant="light" color="red" onClick={() => void clearSegments(trains[editingSegmentsId])}>区間を空にする</Button>
            <Button size="xs" variant="subtle" onClick={() => setEditingSegmentsId(null)}>閉じる</Button>
          </Group>
          <div style={{ fontSize: 12, color: "var(--mantine-color-dimmed)" }}>
            現在: {trains[editingSegmentsId].template_segments.length === 0
              ? "未設定"
              : trains[editingSegmentsId].template_segments.map((seg) => `${templateTrains[seg.template_train_id]?.name ?? seg.template_train_id} (${stationName(seg.start_station_id)} → ${stationName(seg.end_station_id)})`).join(", ")}
          </div>
          <div style={{ fontSize: 12, color: "var(--mantine-color-dimmed)" }}>
            ※複数のテンプレート参照を順に設定できます（置換保存）。駅候補は選択中テンプレート列車の駅に絞り込みます。
          </div>
        </Stack>
      )}
    </Stack>
  );
}

export class TrainViewerExtension implements WeaverailExtension {
  id = "weaverail.core.train-viewer";
  metadata = { name: "列車一覧", description: "" };
  activate(api: WeaverailApi) {
    api.ui.registerPanel({
      id: "weaverail.train-viewer.main-panel",
      label: "列車",
      slot: "main",
      render: () => <TrainViewer />,
    });
  }
  deactivate(): void {}
}
