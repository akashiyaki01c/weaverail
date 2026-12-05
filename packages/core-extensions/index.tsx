import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "../api";
import { useEffect, useState } from "react";
import { Button, Group, Text } from "@mantine/core";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useProjectEvents } from "../app/src/useProjectEvents";
import { useSelection } from "../app/src/SelectionContext";
import type { ProjectFileInfo, ValidationReportDto } from "@weaverail/api";

type ValidationFailurePayload = {
  kind: "project_validation_failed";
  error_count: number;
  warning_count: number;
  diagnostics: Array<{
    level: string;
    rule_id: string;
    rule_description: string;
    message: string;
    path: string | null;
  }>;
};

export * from "./StationViewer";
export * from "./LineViewer";
export * from "./LineSegmentInspector";
export * from "./TrainTypeViewer";
export * from "./TemplateTrainViewer";
export * from "./TemplateTrainSegmentInspector";
export * from "./TimetableViewer";
export * from "./TrainViewer";
export * from "./ScriptConsoleExtension";

function ProjectToolbar() {
  const { manager } = useExtensionManager();
  const { clearSelection } = useSelection();
  const [info, setInfo] = useState<ProjectFileInfo | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [validation, setValidation] = useState<ValidationReportDto | null>(null);
  const [undoable, setUndoable] = useState(false);
  const [redoable, setRedoable] = useState(false);

  const reload = async () => {
    try {
      const [nextInfo, canUndo, canRedo] = await Promise.all([
        manager.api.ops.getProjectFileInfo(),
        manager.api.ops.undoable(),
        manager.api.ops.redoable(),
      ]);
      setInfo(nextInfo);
      setUndoable(canUndo);
      setRedoable(canRedo);
    } catch (e) {
      setError(String(e));
    }
  };

  useEffect(() => { void reload(); }, []);
  useProjectEvents(() => {
    setValidation(null);
    void reload();
  });

  const formatError = (e: unknown) => {
    const raw = (() => {
      if (typeof e === "string") return e;
      if (e && typeof e === "object") {
        const any = e as Record<string, unknown>;
        if (typeof any.Message === "string") return any.Message;
        if (typeof any.message === "string") return any.message;
        return JSON.stringify(e);
      }
      return String(e);
    })();

    try {
      const parsed = JSON.parse(raw) as Partial<ValidationFailurePayload>;
      if (parsed.kind === "project_validation_failed" && Array.isArray(parsed.diagnostics)) {
        const lines = parsed.diagnostics.slice(0, 20).map((d) => {
          const where = d.path ? ` (${d.path})` : "";
          const msg = d.message ? `: ${d.message}` : "";
          return `[${d.level}] ${d.rule_id}${msg}${where}`;
        });
        return `読み込み時検証に失敗しました（エラー ${parsed.error_count ?? 0} 件 / 警告 ${parsed.warning_count ?? 0} 件）\n${lines.join("\n")}`;
      }
    } catch {
      // not JSON
    }
    return raw;
  };

  const run = async (fn: () => Promise<string | null>) => {
    try {
      setError(null);
      setNotice(null);
      const message = await fn();
      if (message === null) return;
      await reload();
      if (message) setNotice(message);
    } catch (e) {
      setError(formatError(e));
    }
  };

  const confirmDiscardIfDirty = async () => {
    if (!info?.dirty) return true;
    return window.confirm("未保存の変更があります。破棄して続行しますか？");
  };

  const runWithDirtyConfirm = async (fn: () => Promise<string | null>) => {
    if (!(await confirmDiscardIfDirty())) return;
    await run(async () => {
      const message = await fn();
      if (message === null) return null;
      clearSelection();
      return message;
    });
  };

  const name = info?.path ? info.path.split("/").pop() : "未保存プロジェクト";
  const dirty = info?.dirty ? " *" : "";

  return (
    <div style={{ padding: 8 }}>
      <Group gap="xs" mb="xs">
        <Button size="xs" variant="light" onClick={() => void runWithDirtyConfirm(async () => { await manager.api.ops.newProject(); return "新規プロジェクトを作成しました。"; })}>新規</Button>
        <Button size="xs" variant="light" onClick={() => void runWithDirtyConfirm(async () => {
          const result = await manager.api.ops.openProject();
          return result ? "プロジェクトを読み込みました。" : null;
        })}>開く</Button>
        <Button size="xs" variant="light" onClick={() => void runWithDirtyConfirm(async () => {
          const result = await manager.api.ops.openProjectFolder();
          return result ? "プロジェクトを読み込みました。" : null;
        })}>フォルダを開く</Button>
        <Button size="xs" variant="light" onClick={() => void runWithDirtyConfirm(async () => { await manager.api.ops.openSampleProject(); return "サンプルプロジェクトを読み込みました。"; })}>サンプル</Button>
        <Button size="xs" variant="light" onClick={() => void run(async () => {
          if (!info?.path) {
            const result = await manager.api.ops.saveProjectAs();
            return result ? "保存しました。" : null;
          }
          await manager.api.ops.saveProject();
          return "保存しました。";
        })}>保存</Button>
        <Button size="xs" variant="light" onClick={() => void run(async () => {
          const result = await manager.api.ops.saveProjectAs();
          return result ? "保存しました。" : null;
        })}>別名で保存</Button>
      </Group>
      <Group gap="xs" mb="xs">
        <Button size="xs" variant="subtle" disabled={!undoable} onClick={() => void run(async () => { await manager.api.ops.undo(); return "元に戻しました。"; })}>元に戻す</Button>
        <Button size="xs" variant="subtle" disabled={!redoable} onClick={() => void run(async () => { await manager.api.ops.redo(); return "やり直しました。"; })}>やり直し</Button>
      </Group>
      <Text size="xs" c="dimmed">{name}{dirty}</Text>
      {info?.path && <Text size="xs" c="dimmed" style={{ wordBreak: "break-all" }}>{info.path}</Text>}
      {notice && <Text size="xs" c="green">{notice}</Text>}
      <Group gap="xs" mb="xs">
        <Button size="xs" variant="subtle" onClick={() => void run(async () => { setValidation(await manager.api.ops.validateProject()); return ""; })}>検証</Button>
        {validation && <Text size="xs" c={validation.ok ? "green" : "red"}>{(() => {
          const errors = validation.diagnostics.filter(d => d.level === "Error").length;
          const warnings = validation.diagnostics.filter(d => d.level === "Warning").length;
          return validation.ok ? `問題なし（警告 ${warnings} 件）` : `エラー ${errors} 件 / 警告 ${warnings} 件`;
        })()}</Text>}
      </Group>
      {validation && validation.diagnostics.length > 0 && (
        <div style={{ maxHeight: 160, overflow: "auto", fontSize: 12 }}>
          {validation.diagnostics.slice(0, 50).map((d, i) => (
            <div key={i} style={{ color: d.level === "Error" ? "crimson" : "#b26a00" }}>
              [{d.level}] {d.message}{d.path ? ` (${d.path})` : ""}
            </div>
          ))}
        </div>
      )}
      {error && <Text size="xs" c="red" style={{ whiteSpace: "pre-wrap" }}>{error}</Text>}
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
        return <ProjectToolbar />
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
