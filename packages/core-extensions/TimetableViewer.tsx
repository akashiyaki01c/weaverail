import { useCallback, useEffect, useMemo, useState } from "react";
import { Button, Group, Stack, Table, Text, TextInput } from "@mantine/core";
import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "@weaverail/api";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useProjectEvents } from "../app/src/useProjectEvents";
import { useSelection } from "../app/src/SelectionContext";
import type { LineSegment, Station, Timetable, Train } from "@weaverail/types";
import { EmptyMessage } from "./EmptyMessage";

export function TimetableViewer() {
  const { manager } = useExtensionManager();
  const { selection, selectTimetable, clearSelection } = useSelection();
  const [timetables, setTimetables] = useState<Record<string, Timetable>>({});
  const [segments, setSegments] = useState<Record<string, LineSegment>>({});
  const [stations, setStations] = useState<Record<string, Station>>({});
  const [trains, setTrains] = useState<Record<string, Train>>({});
  const [newName, setNewName] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingName, setEditingName] = useState("");
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    const [nextTimetables, nextSegments, nextStations, nextTrains] = await Promise.all([
      manager.api.data.getTimetables(),
      manager.api.data.getSegments(),
      manager.api.data.getStations(),
      manager.api.data.getTrains(),
    ]);
    setTimetables(nextTimetables);
    setSegments(nextSegments);
    setStations(nextStations);
    setTrains(nextTrains);
  }, [manager]);

  useEffect(() => { void reload(); }, [reload]);
  useProjectEvents(() => { void reload(); });

  const add = async () => {
    const name = newName.trim();
    if (!name) return;
    try {
      setError(null);
      const id = await manager.api.ops.timetable.newTimetableId();
      await manager.api.ops.timetable.addTimetable({ id, name, segment_train_orders: {}, properties: {} } as Timetable);
      setNewName("");
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const rename = async (id: string) => {
    const name = editingName.trim();
    if (!name) return;
    try { setError(null); await manager.api.ops.timetable.renameTimetable(id, name); setEditingId(null); selectTimetable(id, name); await reload(); }
    catch (e) { setError(String(e)); }
  };

  const remove = async (id: string) => {
    try { setError(null); await manager.api.ops.timetable.removeTimetable(id); clearSelection(); await reload(); }
    catch (e) { setError(String(e)); }
  };

  const values = Object.values(timetables);
  const selectedTimetableId = selection?.kind === "timetable" ? selection.id : null;
  const selectedTimetable = selectedTimetableId ? timetables[selectedTimetableId] : null;

  const segmentLabel = (segmentId: string) => {
    const seg = segments[segmentId];
    if (!seg) return segmentId;
    const start = stations[seg.start_station]?.name ?? seg.start_station;
    const end = stations[seg.end_station]?.name ?? seg.end_station;
    return `${start} - ${end}`;
  };

  const orderRows = useMemo(() => {
    if (!selectedTimetable) return [];
    return Object.entries(selectedTimetable.segment_train_orders).flatMap(([segmentId, orders]) => {
      const rows: Array<{ segmentId: string; isReversed: boolean; label: string; order: string[] }> = [];
      rows.push({
        segmentId,
        isReversed: false,
        label: `${segmentLabel(segmentId)}（順行）`,
        order: orders.prograde.order,
      });
      rows.push({
        segmentId,
        isReversed: true,
        label: `${segmentLabel(segmentId)}（逆行）`,
        order: orders.retrograde.order,
      });
      return rows;
    });
  }, [selectedTimetable, segments, stations]);

  const moveOrder = async (segmentId: string, isReversed: boolean, fromIndex: number, toIndex: number) => {
    if (!selectedTimetableId) return;
    try {
      setError(null);
      await manager.api.ops.timetable.changeTrainOrder(selectedTimetableId, segmentId, isReversed, fromIndex, toIndex);
      await reload();
    } catch (e) { setError(String(e)); }
  };

  return (
    <Stack>
      <Group>
        <TextInput label="時刻表名" placeholder="時刻表名" value={newName} onChange={(e) => setNewName(e.currentTarget.value)} onKeyDown={(e)=>{if(e.key==='Enter') void add();}} />
        <Button onClick={() => void add()}>時刻表を追加</Button>
      </Group>
      {error && <div style={{ color: "crimson", whiteSpace: "pre-wrap" }}>{error}</div>}
      <Table>
        <Table.Thead>
          <Table.Tr>
            <Table.Th>時刻表名</Table.Th>
            <Table.Th>ID</Table.Th>
            <Table.Th>駅間順序数</Table.Th>
            <Table.Th>操作</Table.Th>
          </Table.Tr>
        </Table.Thead>
        <Table.Tbody>
          {values.map((timetable) => (
            <Table.Tr key={timetable.id} bg={selectedTimetableId === timetable.id ? "var(--mantine-color-blue-light)" : undefined}>
              <Table.Td>
                {editingId === timetable.id ? (
                  <Group gap="xs">
                    <TextInput value={editingName} onChange={(e)=>setEditingName(e.currentTarget.value)} onKeyDown={(e)=>{if(e.key==='Enter') void rename(timetable.id);}} size="xs" />
                    <Button size="xs" onClick={() => void rename(timetable.id)}>保存</Button>
                    <Button size="xs" variant="subtle" onClick={() => setEditingId(null)}>取消</Button>
                  </Group>
                ) : (
                  <Button variant="subtle" size="compact-xs" onClick={() => { setEditingId(timetable.id); setEditingName(timetable.name); selectTimetable(timetable.id, timetable.name); }}>{timetable.name}</Button>
                )}
              </Table.Td>
              <Table.Td>{timetable.id}</Table.Td>
              <Table.Td>{Object.keys(timetable.segment_train_orders).length}</Table.Td>
              <Table.Td>
                <Button size="xs" color="red" variant="subtle" onClick={() => void remove(timetable.id)}>削除</Button>
              </Table.Td>
            </Table.Tr>
          ))}
        </Table.Tbody>
      </Table>
      {values.length === 0 && <EmptyMessage text="時刻表がありません。" />}

      <Stack gap="xs" mt="md">
        <Text fw={600}>列車順序</Text>
        {!selectedTimetable && <Text c="dimmed">時刻表を選択すると駅間ごとの列車順序を編集できます。</Text>}
        {selectedTimetable && orderRows.length === 0 && <Text c="dimmed">この時刻表には駅間順序がありません。</Text>}
        {selectedTimetable && orderRows.map((row) => (
          <Stack key={`${row.segmentId}:${row.isReversed ? "r" : "p"}`} gap={4} style={{ border: "1px solid #ddd", padding: 8, borderRadius: 6 }}>
            <Text size="sm" fw={500}>{row.label}</Text>
            {row.order.length === 0 && <Text size="xs" c="dimmed">列車なし</Text>}
            {row.order.map((trainId, index) => (
              <Group key={`${trainId}:${index}`} gap="xs">
                <Text size="sm" style={{ minWidth: 220 }}>{index + 1}. {trains[trainId]?.name || trainId}</Text>
                <Button size="compact-xs" variant="light" disabled={index === 0} onClick={() => void moveOrder(row.segmentId, row.isReversed, index, index - 1)}>上へ</Button>
                <Button size="compact-xs" variant="light" disabled={index === row.order.length - 1} onClick={() => void moveOrder(row.segmentId, row.isReversed, index, index + 1)}>下へ</Button>
              </Group>
            ))}
          </Stack>
        ))}
      </Stack>
    </Stack>
  );
}

export class TimetableViewerExtension implements WeaverailExtension {
  id = "weaverail.core.timetable-viewer";
  metadata = { name: "時刻表一覧", description: "" };
  activate(api: WeaverailApi) {
    api.ui.registerPanel({
      id: "weaverail.timetable-viewer.main-panel",
      label: "時刻表",
      slot: "main",
      render: () => <TimetableViewer />,
    });
  }
  deactivate(): void {}
}
