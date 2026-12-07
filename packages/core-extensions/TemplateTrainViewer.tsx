import { useCallback, useEffect, useState } from "react";
import { Button, Group, NativeSelect, Stack, Table, TextInput } from "@mantine/core";
import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "@weaverail/api";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useSelection } from "../app/src/SelectionContext";
import { useProjectEvents } from "../app/src/useProjectEvents";
import type { TemplateTrain, TrainType } from "@weaverail/types";
import { EmptyMessage } from "./EmptyMessage";

export function TemplateTrainViewer() {
  const { manager } = useExtensionManager();
  const { selection, selectTemplateTrain, clearSelection } = useSelection();
  const [templateTrains, setTemplateTrains] = useState<Record<string, TemplateTrain>>({});
  const [trainTypes, setTrainTypes] = useState<Record<string, TrainType>>({});
  const [newName, setNewName] = useState("");
  const [newTypeId, setNewTypeId] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingName, setEditingName] = useState("");
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    const [templates, types] = await Promise.all([
      manager.api.data.getTemplateTrains(),
      manager.api.data.getTrainTypes(),
    ]);
    setTemplateTrains(templates);
    setTrainTypes(types);
    const typeIds = Object.keys(types);
    if (!newTypeId && typeIds.length > 0) setNewTypeId(typeIds[0]);
  }, [manager, newTypeId]);

  useEffect(() => { void reload(); }, [reload]);
  useProjectEvents(() => { void reload(); });

  const add = async () => {
    const name = newName.trim();
    if (!name || !newTypeId) return;
    try {
      setError(null);
      const id = await manager.api.ops.templateTrain.newTemplateTrainId();
      await manager.api.ops.templateTrain.addTemplateTrain({
        id,
        name,
        train_type_id: newTypeId,
        start_station: null,
        segments: [],
        properties: {},
      } as unknown as TemplateTrain);
      setNewName("");
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const rename = async (id: string) => {
    const name = editingName.trim();
    if (!name) return;
    try { setError(null); await manager.api.ops.templateTrain.renameTemplateTrain(id, name); setEditingId(null); selectTemplateTrain(id, name); await reload(); }
    catch (e) { setError(String(e)); }
  };

  const remove = async (id: string) => {
    try { setError(null); await manager.api.ops.templateTrain.removeTemplateTrain(id); if (selection?.kind === "template-train" && selection.id === id) clearSelection(); await reload(); }
    catch (e) { setError(String(e)); }
  };

  const selectedId = selection?.kind === "template-train" ? selection.id : null;
  const selected = selectedId ? templateTrains[selectedId] : undefined;
  const popBack = async () => {
    if (!selectedId) return;
    try { setError(null); await manager.api.ops.templateTrain.popBackTemplateTrainSegment(selectedId); await reload(); }
    catch (e) { setError(String(e)); }
  };
  const popFront = async () => {
    if (!selectedId) return;
    try { setError(null); await manager.api.ops.templateTrain.popFrontTemplateTrainSegment(selectedId); await reload(); }
    catch (e) { setError(String(e)); }
  };

  const values = Object.values(templateTrains);
  const typeOptions = Object.values(trainTypes).map((t) => ({ value: t.id, label: t.name }));

  return (
    <Stack>
      <Group align="end">
        <TextInput label="テンプレート列車名" placeholder="名称" value={newName} onChange={(e) => setNewName(e.currentTarget.value)} onKeyDown={(e)=>{if(e.key==='Enter') void add();}} />
        <NativeSelect label="列車種別" data={typeOptions} value={newTypeId} onChange={(e) => setNewTypeId(e.currentTarget.value)} />
        <Button onClick={() => void add()} disabled={!newTypeId}>追加</Button>
      </Group>
      {error && <div style={{ color: "crimson" }}>{error}</div>}
      <Table>
        <Table.Thead>
          <Table.Tr>
            <Table.Th>テンプレート列車名</Table.Th>
            <Table.Th>ID</Table.Th>
            <Table.Th>列車種別</Table.Th>
            <Table.Th>区間数</Table.Th>
            <Table.Th>操作</Table.Th>
          </Table.Tr>
        </Table.Thead>
        <Table.Tbody>
          {values.map((templateTrain) => (
            <Table.Tr key={templateTrain.id} bg={selectedId === templateTrain.id ? "var(--mantine-color-blue-light)" : undefined}>
              <Table.Td>
                {editingId === templateTrain.id ? (
                  <Group gap="xs">
                    <TextInput value={editingName} onChange={(e)=>setEditingName(e.currentTarget.value)} onKeyDown={(e)=>{if(e.key==='Enter') void rename(templateTrain.id);}} size="xs" />
                    <Button size="xs" onClick={() => void rename(templateTrain.id)}>保存</Button>
                    <Button size="xs" variant="subtle" onClick={() => setEditingId(null)}>取消</Button>
                  </Group>
                ) : (
                  <Button variant="subtle" size="compact-xs" onClick={() => { setEditingId(templateTrain.id); setEditingName(templateTrain.name); selectTemplateTrain(templateTrain.id, templateTrain.name); }}>
                    {templateTrain.name}
                  </Button>
                )}
              </Table.Td>
              <Table.Td>{templateTrain.id}</Table.Td>
              <Table.Td>{trainTypes[templateTrain.train_type_id]?.name ?? templateTrain.train_type_id}</Table.Td>
              <Table.Td>{templateTrain.segments.length}</Table.Td>
              <Table.Td><Button size="xs" color="red" variant="subtle" onClick={() => void remove(templateTrain.id)}>削除</Button></Table.Td>
            </Table.Tr>
          ))}
        </Table.Tbody>
      </Table>
      {values.length === 0 && <EmptyMessage text="テンプレート列車がありません。" />}
      <Stack gap="xs" mt="md">
        <div style={{ fontWeight: 600 }}>区間編集</div>
        <Group>
          <Button variant="light" onClick={() => void popFront()} disabled={!selected || selected.segments.length === 0}>先頭を削除</Button>
          <Button variant="light" onClick={() => void popBack()} disabled={!selected || selected.segments.length === 0}>末尾を削除</Button>
        </Group>
        {selected ? <div style={{ fontSize: 12, color: "var(--mantine-color-dimmed)" }}>選択中: {selected.name} / 区間数 {selected.segments.length}</div> : <EmptyMessage text="テンプレート列車を選択すると区間を編集できます。" />}
      </Stack>
    </Stack>
  );
}

export class TemplateTrainViewerExtension implements WeaverailExtension {
  id = "weaverail.core.template-train-viewer";
  metadata = { name: "テンプレート列車一覧", description: "" };
  activate(api: WeaverailApi) {
    api.ui.registerPanel({
      id: "weaverail.template-train-viewer.main-panel",
      label: "テンプレート列車",
      slot: "main",
      render: () => <TemplateTrainViewer />,
    });
  }
  deactivate(): void {}
}
