import { useCallback, useEffect, useState } from "react";
import { Button, Group, Stack, Table, TextInput } from "@mantine/core";
import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "@weaverail/api";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useProjectEvents } from "../app/src/useProjectEvents";
import { useSelection } from "../app/src/SelectionContext";
import type { Timetable } from "@weaverail/types";
import { EmptyMessage } from "./EmptyMessage";

export function TimetableViewer() {
  const { manager } = useExtensionManager();
  const { selectTimetable, clearSelection } = useSelection();
  const [timetables, setTimetables] = useState<Record<string, Timetable>>({});
  const [newName, setNewName] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingName, setEditingName] = useState("");
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    setTimetables(await manager.api.data.getTimetables());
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
    try { setError(null); await manager.api.ops.timetable.renameTimetable(id, name); setEditingId(null); await reload(); }
    catch (e) { setError(String(e)); }
  };

  const remove = async (id: string) => {
    try { setError(null); await manager.api.ops.timetable.removeTimetable(id); clearSelection(); await reload(); }
    catch (e) { setError(String(e)); }
  };

  const values = Object.values(timetables);

  return (
    <Stack>
      <Group>
        <TextInput label="時刻表名" placeholder="時刻表名" value={newName} onChange={(e) => setNewName(e.currentTarget.value)} onKeyDown={(e)=>{if(e.key==='Enter') void add();}} />
        <Button onClick={() => void add()}>時刻表を追加</Button>
      </Group>
      {error && <div style={{ color: "crimson" }}>{error}</div>}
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
            <Table.Tr key={timetable.id}>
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
