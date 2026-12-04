import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "../api";
import { useEffect, useState } from "react";
import { Button, Group, Text } from "@mantine/core";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useProjectEvents } from "../app/src/useProjectEvents";
import type { ProjectFileInfo } from "@weaverail/api";
import { TestViwer } from "./TestViewer";

export * from "./StationViewer";
export * from "./LineViewer";
export * from "./LineSegmentInspector";
export * from "./TrainTypeViewer";
export * from "./TemplateTrainViewer";
export * from "./TemplateTrainSegmentInspector";
export * from "./TimetableViewer";
export * from "./ScriptConsoleExtension";

function ProjectToolbar() {
  const { manager } = useExtensionManager();
  const [info, setInfo] = useState<ProjectFileInfo | null>(null);
  const [error, setError] = useState<string | null>(null);

  const reload = async () => {
    try {
      setInfo(await manager.api.ops.getProjectFileInfo());
    } catch (e) {
      setError(String(e));
    }
  };

  useEffect(() => { void reload(); }, []);
  useProjectEvents(() => { void reload(); });

  const run = async (fn: () => Promise<unknown>) => {
    try {
      setError(null);
      await fn();
      await reload();
    } catch (e) {
      setError(String(e));
    }
  };

  const name = info?.path ? info.path.split("/").pop() : "未保存プロジェクト";
  const dirty = info?.dirty ? " *" : "";

  return (
    <div style={{ padding: 8 }}>
      <Group gap="xs" mb="xs">
        <Button size="xs" variant="light" onClick={() => void run(() => manager.api.ops.newProject())}>新規</Button>
        <Button size="xs" variant="light" onClick={() => void run(() => manager.api.ops.openProject())}>開く</Button>
        <Button size="xs" variant="light" onClick={() => void run(() => manager.api.ops.openProjectFolder())}>フォルダを開く</Button>
        <Button size="xs" variant="light" onClick={() => void run(() => manager.api.ops.saveProject())}>保存</Button>
        <Button size="xs" variant="light" onClick={() => void run(() => manager.api.ops.saveProjectAs())}>別名で保存</Button>
      </Group>
      <Text size="xs" c="dimmed">{name}{dirty}</Text>
      {error && <Text size="xs" c="red">{error}</Text>}
    </div>
  );
}

export class CoreExtensions implements WeaverailExtension {
  id: string = "weaverail.core-extensions";
  metadata = { name: "コア拡張機能", description: "" };
  activate(api: WeaverailApi) {
    api.ui.registerPanel({
      id: "weaverail.core-extensions.main-panel",
      label: "メイン",
      slot: "main",
      render: function (): React.ReactNode {
        return <></>
      }
    })
    api.ui.registerPanel({
      id: "weaverail.core-extensions.toolbar-panel",
      label: "プロジェクト",
      slot: "sidebar",
      render: function (): React.ReactNode {
        return <><ProjectToolbar /><TestViwer /></>
      }
    })
    api.ui.registerPanel({
      id: "weaverail.core-extensions.toolbar2-panel",
      label: "サブ",
      slot: "sidebar",
      render: function (): React.ReactNode {
        return <>さぶ2だよ〜(拡張機能側)</>
      }
    })
  }
  deactivate(): void {
  
  }
}
