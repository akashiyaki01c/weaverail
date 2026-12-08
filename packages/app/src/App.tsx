import "flexlayout-react/style/light.css";
import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  IJsonTabNode,
  Layout,
  Model,
  TabNode,
} from "flexlayout-react";
import { InitLayout } from "./initLayout";
import {
  CoreExtensions,
  LineViewerExtension,
  LineSegmentInspectorExtension,
  StationViewerExtension,
  TrackInspectorExtension,
  TimetableViewerExtension,
  TrainViewerExtension,
  TemplateTrainViewerExtension,
  TemplateTrainSegmentInspectorExtension,
  TrainTypeViewerExtension,
  ScriptConsoleExtension,
} from "@weaverail/core-extensions";
import { useExtensionManager } from "./ExtensionContext";
import { DiagramViewerExtension } from "@weaverail/core-extensions/DiagramViewer";
import { ask } from '@tauri-apps/plugin-dialog';


const FlexLayout = Layout as any;

function App() {
  const [model, setModel] = useState<Model>(InitLayout);
  const { manager } = useExtensionManager();

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void getCurrentWindow()
      .onCloseRequested(async (event) => {
        try {
          const info = await manager.api.ops.getProjectFileInfo();
          if (!info.dirty) return;
          console.log(info)
          
          const ok = await ask("未保存の変更があります。保存せずに閉じますか？");
          if (!ok) event.preventDefault();
        } catch {
          // If state cannot be checked, do not block closing.
        }
      })
      .then((fn) => {
        unlisten = fn;
      });
    return () => {
      unlisten?.();
    };
  }, [manager]);

  useEffect(() => {
    const unbindPanelRegistered = manager.on("panel-registered", (payload) => {
      setModel((currentModel) => {
        if (payload.slot === "main") {
          const json = currentModel.toJson();
          const rootRow = json.layout.children?.[0];
          if (rootRow && "children" in rootRow) {
            rootRow.children = [
              ...(rootRow.children ?? []),
              {
                type: "tab",
                component: payload.panelId,
                id: payload.panelId,
                name: payload.name,
              } satisfies IJsonTabNode,
            ];
          }
          return Model.fromJson(json);
        } else {
          // border
          const json = currentModel.toJson();
          const addTo = (location: "left" | "right" | "bottom") => {
            const tabs = json.borders?.find((v) => v.location === location);
            if (!tabs) return;
            tabs.children = [
              ...(tabs.children ?? []),
              {
                type: "tab",
                component: payload.panelId,
                id: payload.panelId,
                name: payload.name,
              } satisfies IJsonTabNode,
            ];
          };
          switch (payload.slot) {
            case "sidebar":
              addTo("left");
              break;
            case "inspector":
              addTo("right");
              break;
            case "bottom":
              addTo("bottom");
              break;
          }
          return Model.fromJson(json);
        }
      });
    });

    const unbindPanelUnregistered = manager.on("panel-unregistered", (payload) => {
      setModel((currentModel) => {
        const json = currentModel.toJson();
        const rootRow = json.layout.children?.[0];
        if (rootRow && "children" in rootRow) {
          rootRow.children = (rootRow.children ?? []).filter(
            (node) => node.id !== payload.panelId,
          );
        }
        json.borders?.forEach((border) => {
          border.children = (border.children ?? []).filter(
            (node) => node.id !== payload.panelId,
          );
        });
        return Model.fromJson(json);
      });
    });

    void Promise.all([
      manager.addExtension(new CoreExtensions()),
      manager.addExtension(new StationViewerExtension()),
      manager.addExtension(new TrackInspectorExtension()),
      manager.addExtension(new LineViewerExtension()),
      manager.addExtension(new LineSegmentInspectorExtension()),
      manager.addExtension(new TrainTypeViewerExtension()),
      manager.addExtension(new TemplateTrainViewerExtension()),
      manager.addExtension(new TemplateTrainSegmentInspectorExtension()),
      manager.addExtension(new TimetableViewerExtension()),
      manager.addExtension(new TrainViewerExtension()),
      manager.addExtension(new ScriptConsoleExtension()),
      manager.addExtension(new DiagramViewerExtension()),
    ]).catch((error: unknown) => {
      console.error("Failed to activate extension", error);
    });

    return () => {
      unbindPanelRegistered();
      unbindPanelUnregistered();
    };
  }, [manager]);

  const factory = (node: TabNode): React.ReactNode => {
    const name = node.getComponent();
    const panel = manager.api.ui.getPanelById(name!);
    if (!panel) {
      return <>unknown {name}</>;
    }
    return panel.render();
  };

  return (
    <div className="h-screen w-screen overflow-hidden">
      <FlexLayout model={model} factory={factory} />
    </div>
  );
}

export default App;
