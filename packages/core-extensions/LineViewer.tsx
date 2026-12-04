import { useCallback, useEffect, useState } from "react";
import { Button, Group, Stack, Table, TextInput } from "@mantine/core";
import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "@weaverail/api";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useSelection } from "../app/src/SelectionContext";
import { useProjectEvents } from "../app/src/useProjectEvents";
import type { Line } from "@weaverail/types";
import { EmptyMessage } from "./EmptyMessage";

export function LineViewer() {
  const { manager } = useExtensionManager();
  const { selectLine, clearSelection } = useSelection();
  const [lines, setLines] = useState<Record<string, Line>>({});
  const [newLineName, setNewLineName] = useState("");
  const [editingLineId, setEditingLineId] = useState<string | null>(null);
  const [editingLineName, setEditingLineName] = useState("");
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    setLines(await manager.api.data.getLines());
  }, [manager]);

  useEffect(() => { void reload(); }, [reload]);
  useProjectEvents(() => { void reload(); });

  const addLine = async () => {
    const name = newLineName.trim();
    if (!name) return;
    try {
      setError(null);
      const id = await manager.api.ops.line.newLineId();
      await manager.api.ops.line.addLine({ id, name, segments: [], properties: {} } as Line);
      setNewLineName("");
      await reload();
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
      clearSelection();
      await reload();
    } catch (e) { setError(String(e)); }
  };

  const values = Object.values(lines);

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
      {error && <div style={{ color: "crimson" }}>{error}</div>}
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
            <Table.Tr key={line.id}>
              <Table.Td>
                {editingLineId === line.id ? (
                  <Group gap="xs">
                    <TextInput value={editingLineName} onChange={(e) => setEditingLineName(e.currentTarget.value)} onKeyDown={(e)=>{if(e.key==='Enter') void renameLine(line.id);}} size="xs" />
                    <Button size="xs" onClick={() => void renameLine(line.id)}>保存</Button>
                    <Button size="xs" variant="subtle" onClick={() => setEditingLineId(null)}>取消</Button>
                  </Group>
                ) : (
                  <Button variant="subtle" size="compact-xs" onClick={() => { setEditingLineId(line.id); setEditingLineName(line.name); selectLine(line.id, line.name); }}>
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
