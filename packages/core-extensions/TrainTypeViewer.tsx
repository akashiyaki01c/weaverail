import { useCallback, useEffect, useState } from "react";
import { Button, Group, Stack, Table, TextInput } from "@mantine/core";
import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "@weaverail/api";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useProjectEvents } from "../app/src/useProjectEvents";
import { useSelection } from "../app/src/SelectionContext";
import type { TrainType } from "@weaverail/types";
import { EmptyMessage } from "./EmptyMessage";

export function TrainTypeViewer() {
  const { manager } = useExtensionManager();
  const { selection, selectTrainType, clearSelection } = useSelection();
  const [trainTypes, setTrainTypes] = useState<Record<string, TrainType>>({});
  const [newName, setNewName] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingName, setEditingName] = useState("");
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    setTrainTypes(await manager.api.data.getTrainTypes());
  }, [manager]);

  useEffect(() => { void reload(); }, [reload]);
  useProjectEvents(() => { void reload(); });

  const add = async () => {
    const name = newName.trim();
    if (!name) return;
    try {
      setError(null);
      const id = await manager.api.ops.trainType.newTrainTypeId();
      await manager.api.ops.trainType.addTrainType({ id, name, properties: {} } as TrainType);
      setNewName("");
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const rename = async (id: string) => {
    const name = editingName.trim();
    if (!name) return;
    try { setError(null); await manager.api.ops.trainType.renameTrainType(id, name); setEditingId(null); selectTrainType(id, name); await reload(); }
    catch (e) { setError(String(e)); }
  };

  const remove = async (id: string) => {
    try { setError(null); await manager.api.ops.trainType.removeTrainType(id); if (selection?.kind === "train-type" && selection.id === id) clearSelection(); await reload(); }
    catch (e) { setError(String(e)); }
  };

  const values = Object.values(trainTypes);

  return (
    <Stack>
      <Group>
        <TextInput label="列車種別名" placeholder="列車種別名" value={newName} onChange={(e) => setNewName(e.currentTarget.value)} onKeyDown={(e)=>{if(e.key==='Enter') void add();}} />
        <Button onClick={() => void add()}>列車種別を追加</Button>
      </Group>
      {error && <div style={{ color: "crimson" }}>{error}</div>}
      <Table>
        <Table.Thead>
          <Table.Tr>
            <Table.Th>列車種別名</Table.Th>
            <Table.Th>ID</Table.Th>
            <Table.Th>操作</Table.Th>
          </Table.Tr>
        </Table.Thead>
        <Table.Tbody>
          {values.map((trainType) => (
            <Table.Tr key={trainType.id} bg={selection?.kind === "train-type" && selection.id === trainType.id ? "var(--mantine-color-blue-light)" : undefined}>
              <Table.Td>
                {editingId === trainType.id ? (
                  <Group gap="xs">
                    <TextInput value={editingName} onChange={(e)=>setEditingName(e.currentTarget.value)} onKeyDown={(e)=>{if(e.key==='Enter') void rename(trainType.id);}} size="xs" />
                    <Button size="xs" onClick={() => void rename(trainType.id)}>保存</Button>
                    <Button size="xs" variant="subtle" onClick={() => setEditingId(null)}>取消</Button>
                  </Group>
                ) : (
                  <Button variant="subtle" size="compact-xs" onClick={() => { setEditingId(trainType.id); setEditingName(trainType.name); selectTrainType(trainType.id, trainType.name); }}>{trainType.name}</Button>
                )}
              </Table.Td>
              <Table.Td>{trainType.id}</Table.Td>
              <Table.Td>
                <Button size="xs" color="red" variant="subtle" onClick={() => void remove(trainType.id)}>削除</Button>
              </Table.Td>
            </Table.Tr>
          ))}
        </Table.Tbody>
      </Table>
      {values.length === 0 && <EmptyMessage text="列車種別がありません。" />}
    </Stack>
  );
}

export class TrainTypeViewerExtension implements WeaverailExtension {
  id = "weaverail.core.train-type-viewer";
  metadata = { name: "列車種別一覧", description: "" };
  activate(api: WeaverailApi) {
    api.ui.registerPanel({
      id: "weaverail.train-type-viewer.main-panel",
      label: "列車種別",
      slot: "main",
      render: () => <TrainTypeViewer />,
    });
  }
  deactivate(): void {}
}
