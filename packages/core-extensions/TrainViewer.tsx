import { useCallback, useEffect, useState } from "react";
import { Button, Group, NativeSelect, Stack, Table, TextInput } from "@mantine/core";
import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "@weaverail/api";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useSelection } from "../app/src/SelectionContext";
import { useProjectEvents } from "../app/src/useProjectEvents";
import type { Time, Timetable, Train } from "@weaverail/types";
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
  const [newName, setNewName] = useState("");
  const [timetableId, setTimetableId] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingName, setEditingName] = useState("");
  const [editingDepartureId, setEditingDepartureId] = useState<string | null>(null);
  const [editingDepartureTime, setEditingDepartureTime] = useState("");
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    const [nextTrains, nextTimetables] = await Promise.all([
      manager.api.data.getTrains(),
      manager.api.data.getTimetables(),
    ]);
    setTrains(nextTrains);
    setTimetables(nextTimetables);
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
    try { setError(null); await manager.api.ops.train.removeTrain(id); clearSelection(); await reload(); }
    catch (e) { setError(String(e)); }
  };

  const values = Object.values(trains);
  const timetableOptions = Object.values(timetables).map((t) => ({ value: t.id, label: t.name || t.id }));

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
            <Table.Tr key={train.id}>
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
              <Table.Td><Button size="xs" color="red" variant="subtle" onClick={() => void remove(train.id)}>削除</Button></Table.Td>
            </Table.Tr>
          ))}
        </Table.Tbody>
      </Table>
      {values.length === 0 && <EmptyMessage text="列車がありません。" />}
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
