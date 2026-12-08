import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "@weaverail/api";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { LineSegmentId, ResultSvg, StationId, TrainId } from "@weaverail/types";
import { Button, Group, NativeSelect, Text } from "@mantine/core";
import { useProjectEvents } from "../app/src/useProjectEvents";
import { useSelection } from "../app/src/SelectionContext";

interface ViewSettings {
  scale_x: number;
  scale_y: number;
  offset_x: number;
  offset_y: number;
}

interface ViewerProps {
  viewSettings: ViewSettings;
}

function DiagramViewer({ viewSettings }: ViewerProps) {
  const { manager } = useExtensionManager();
  const { selection, selectTrain } = useSelection();
  const outerRef = useRef<HTMLDivElement>(undefined);
  const svgRef = useRef<SVGElement>(undefined);
  const [timetableId, setTimetableId] = useState("");
  const [diagramViewSettingsId, setDiagramViewSettingsId] = useState("");
  const [timetableOptions, setTimetableOptions] = useState<{value:string;label:string}[]>([]);
  const [viewOptions, setViewOptions] = useState<{value:string;label:string}[]>([]);
  const [trainNameById, setTrainNameById] = useState<Record<string, string>>({});
  const [svg, setSvg] = useState<ResultSvg>();
  const [error, setError] = useState<string | null>(null);
  const [warp, setWarp] = useState<{
    [x: LineSegmentId]: {
      upper_y: number;
      lower_y: number;
      segment_id: LineSegmentId;
      is_reversed: boolean;
    };
  }>();
  const [warpSta, setWarpSta] = useState<
    {
      y_coord: number;
      station_id: StationId;
      name: string;
    }[]
  >();
  const maxY = useMemo(() => {
    let max = 0;
    for (const key in warp) {
      if (!Object.hasOwn(warp, key)) continue;
      const element = warp[key];
      max = Math.max(max, element.lower_y);
    }
    return max;
  }, [warp]);

  const [timeRange, setTimeRange] = useState<[number, number]>([
    0,
    24 * 60 * 60,
  ]);
  const waiting = useRef(false);
  const [selectedTrainId, setSelectedTrainId] = useState<TrainId>();

  const loadChoices = useCallback(async () => {
    const project = await manager.api.data.getProject();
    const timetables = Object.values(project.railway.timetables).map((t) => ({ value: t.id, label: t.name || t.id }));
    const views = Object.values(project.views.diagram_views).map((v) => ({ value: v.id, label: v.id }));
    setTrainNameById(Object.fromEntries(Object.values(project.railway.trains).map((tr) => [tr.id, tr.name || tr.id])));
    setTimetableOptions(timetables);
    setViewOptions(views);
    setTimetableId((current) => {
      if (current && timetables.some((t) => t.value === current)) return current;
      return timetables[0]?.value ?? "";
    });
    setDiagramViewSettingsId((current) => {
      if (current && views.some((v) => v.value === current)) return current;
      return views[0]?.value ?? "";
    });
  }, [manager]);

  const reloadWarp = useCallback(async () => {
    if (!diagramViewSettingsId) {
      setWarp(undefined);
      setWarpSta(undefined);
      return;
    }
    try {
      const [nextWarp, nextWarpSta] = await Promise.all([
        manager.api.data.getWarpCoords(diagramViewSettingsId),
        manager.api.data.getWarpStations(diagramViewSettingsId),
      ]);
      setWarp(nextWarp);
      setWarpSta(nextWarpSta);
    } catch (e) {
      setError(String(e));
    }
  }, [manager, diagramViewSettingsId]);

  const reloadSvg = useCallback(async () => {
    if (!timetableId || !diagramViewSettingsId) {
      setSvg(undefined);
      return;
    }
    try {
      setError(null);
      const nextSvg = await manager.api.data.getSvg(
        timetableId,
        diagramViewSettingsId,
        viewSettings,
        Math.max(0, timeRange[0] - 30 * 60),
        Math.max(0, timeRange[1] + 30 * 60),
      );
      setSvg(nextSvg);
    } catch (e) {
      setError(String(e));
    }
  }, [manager, timetableId, diagramViewSettingsId, viewSettings, timeRange]);

  useEffect(() => { void loadChoices(); }, [loadChoices]);
  useEffect(() => { void reloadWarp(); }, [reloadWarp]);
  useEffect(() => { void reloadSvg(); }, [reloadSvg]);
  useProjectEvents(() => { void loadChoices(); void reloadWarp(); void reloadSvg(); });

  useEffect(() => {
    if (selection?.kind === "timetable") {
      setTimetableId(selection.id);
    }
    if (selection?.kind === "train") {
      setSelectedTrainId(selection.id);
    }
  }, [selection]);

  const stationAxis = [];
  for (const key in warp) {
    if (!Object.hasOwn(warp, key)) continue;

    const warpV = warp[key as any];
    stationAxis.push(
      <line
        key={`${key}-upper`}
        x1={0}
        x2={24 * 60 * 60 * viewSettings.scale_x}
        y1={warpV.upper_y * viewSettings.scale_y}
        y2={warpV.upper_y * viewSettings.scale_y}
        stroke="black"
      />,
    );
    stationAxis.push(
      <line
        key={`${key}-lower`}
        x1={0}
        x2={24 * 60 * 60 * viewSettings.scale_x}
        y1={warpV.lower_y * viewSettings.scale_y}
        y2={warpV.lower_y * viewSettings.scale_y}
        stroke="black"
      />,
    );
  }

  const timeAxis = [];
  for (let i = timeRange[0]; i < timeRange[1]; i++) {
    if ((i / 60) % 60 === 0) {
      timeAxis.push(
        <line
          key={i}
          x1={i * viewSettings.scale_x}
          x2={i * viewSettings.scale_x}
          y1={0}
          y2={maxY * viewSettings.scale_y}
          stroke="black"
        />,
      );
    } else if ((i / 60) % 30 === 0) {
      timeAxis.push(
        <line
          key={i}
          x1={i * viewSettings.scale_x}
          x2={i * viewSettings.scale_x}
          y1={0}
          y2={maxY * viewSettings.scale_y}
          stroke="black"
          strokeWidth={0.5}
        />,
      );
    } else if ((i / 60) % 10 === 0) {
      timeAxis.push(
        <line
          key={i}
          x1={i * viewSettings.scale_x}
          x2={i * viewSettings.scale_x}
          y1={0}
          y2={maxY * viewSettings.scale_y}
          stroke="black"
          strokeWidth={0.25}
        />,
      );
    } else if ((i / 60) % 2 === 0) {
      timeAxis.push(
        <line
          key={i}
          x1={i * viewSettings.scale_x}
          x2={i * viewSettings.scale_x}
          y1={0}
          y2={maxY * viewSettings.scale_y}
          stroke="black"
          strokeWidth={0.25}
          strokeDasharray={"4 4"}
        />,
      );
    }
  }

  const onScroll = () => {
    if (waiting.current) return;

    waiting.current = true;

    const outerRect = outerRef.current?.getBoundingClientRect();
    const svgRect = svgRef.current?.getBoundingClientRect();
    const startCoords = (outerRect?.x || 0) - (svgRect?.x || 0);
    const startTime = startCoords / viewSettings.scale_x;
    const endTime = startTime + (outerRect?.width || 0) / viewSettings.scale_x;
    const next: [number, number] = [Math.floor(startTime), Math.ceil(endTime)];
    // Avoid feedback loop: only refetch when the visible range changes materially.
    setTimeRange((prev) => (Math.abs(prev[0]-next[0]) < 60 && Math.abs(prev[1]-next[1]) < 60 ? prev : next));

    setTimeout(() => {
      waiting.current = false;
    }, 150);
  };

  return (
    <>
      <Group p="xs" gap="sm" align="end">
        <NativeSelect label="時刻表" data={timetableOptions.length ? timetableOptions : [{ value: "", label: "(なし)" }]} value={timetableId} onChange={(e) => setTimetableId(e.currentTarget.value)} />
        <NativeSelect label="ビュー" data={viewOptions.length ? viewOptions : [{ value: "", label: "(なし)" }]} value={diagramViewSettingsId} onChange={(e) => setDiagramViewSettingsId(e.currentTarget.value)} />
        <Button size="xs" variant="light" onClick={() => { void reloadWarp(); void reloadSvg(); }}>再描画</Button>
        <Button size="xs" variant="subtle" onClick={() => { setTimeRange([0, 24 * 60 * 60]); }}>終日</Button>
        <Button size="xs" variant="subtle" onClick={() => { setTimeRange((prev) => [Math.max(0, prev[0] - 3600), Math.min(24*60*60, prev[1] + 3600)]); }}>±1h</Button>
        <Text size="xs" c="dimmed">表示範囲: {Math.floor(timeRange[0]/3600)}:{String(Math.floor((timeRange[0]%3600)/60)).padStart(2,'0')} - {Math.floor(timeRange[1]/3600)}:{String(Math.floor((timeRange[1]%3600)/60)).padStart(2,'0')}</Text>
        {selectedTrainId && <Text size="xs">選択列車: {trainNameById[selectedTrainId] ?? selectedTrainId}</Text>}
        {error && <Text size="xs" c="red" style={{ whiteSpace: "pre-wrap" }}>{error}</Text>}
      </Group>
      <div
        onScroll={onScroll}
        onScrollEnd={onScroll}
        style={{
          width: "100%",
          height: "100%",
          overflow: "scroll",
          overscrollBehavior: "none",
        }}
        ref={outerRef as any}
      >
        <div
          style={{
            position: "sticky",
            top: 0,
            height: "50px",
            marginLeft: "100px",
            width: `${24 * 60 * 60 * viewSettings.scale_x}px`,
            background: "rgb(255 255 255 / 0.75)",
            backdropFilter: "blur(2.5px)",
            zIndex: 50,
            borderBottom: "1px solid gray",
          }}
        >
          {[...Array(24)].map((_, i) => (
            <div
              key={i}
              style={{
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                width: "100px",
                height: "50px",
                lineHeight: "1",
                position: "absolute",
                fontSize: "2em",
                left: `calc(${i * 60 * 60 * viewSettings.scale_x}px - 50px)`,
              }}
            >
              <div>{i}</div>
            </div>
          ))}
        </div>
        <div
          style={{
            width: `${24 * 60 * 60 * viewSettings.scale_x + 100}px`,
            height: `${maxY * viewSettings.scale_y}px`,
            display: "flex",
            alignItems: "flex-start",
            position: "relative",
          }}
        >
          <div
            style={{
              width: "100px",
              height: `${maxY * viewSettings.scale_y}px`,
              position: "sticky",
              left: "0",
              top: "0",
              zIndex: 50,
              background: "rgb(255 255 255 / 0.75)",
              backdropFilter: "blur(2.5px)",
              borderRight: "1px solid gray",
            }}
          >
            {warpSta?.map((v) => (
              <>
                <div
                  style={{
                    width: "100px",
                    height: "0.5px",
                    lineHeight: "1",
                    textAlign: "center",
                    position: "absolute",
                    top: `calc(${v.y_coord * viewSettings.scale_y}px - 0.25px)`,
                    background: "black",
                  }}
                />
                <div
                  key={v.station_id + v.y_coord}
                  style={{
                    width: "90px",
                    height: "1em",
                    lineHeight: "1",
                    textAlignLast: "justify",
                    position: "absolute",
                    left: "5px",
                    top: `calc(${v.y_coord * viewSettings.scale_y}px + 0.2em)`,
                  }}
                >
                  {v.name}
                </div>
              </>
            ))}
          </div>
          <div style={{ zIndex: 40 }}>
            <svg
              width={24 * 60 * 60 * viewSettings.scale_x}
              height={maxY * viewSettings.scale_y}
              ref={svgRef as any}
            >
              <g className="station-axis">{stationAxis}</g>
              <g className="time-axis">{timeAxis}</g>
              <g className="trains">
                {svg?.trains.map((t) => (
                  <>
                    <path
                      stroke={selectedTrainId === t.train_id ? "#d9480f" : "black"}
                      strokeWidth={selectedTrainId === t.train_id ? 4 : 2}
                      fill="none"
                      key={`${t.train_id}/}`}
                      d={t.path_string}
                      style={{ cursor: "pointer" }}
                      onClick={() => {
                        setSelectedTrainId(t.train_id);
                        selectTrain(t.train_id, trainNameById[t.train_id] ?? t.train_id);
                      }}
                    ></path>
                  </>
                ))}
              </g>
            </svg>
          </div>
        </div>
        <div
          style={{
            width: "100px",
            height: "50px",
            background: "white",
            position: "absolute",
            top: "0",
            left: "0",
            zIndex: "60",
            borderRight: "1px solid gray",
            borderBottom: "1px solid gray",
          }}
        ></div>
      </div>
    </>
  );
}

function Editor() {
  const [viewSettings, setViewSettings] = useState<ViewSettings>({
    scale_x: 0.125,
    scale_y: 0.25,
    offset_x: 0,
    offset_y: 0,
  });

  return (
    <>
      <div
        style={{
          width: "100%",
          height: "100%",
          display: "flex",
          flexDirection: "column",
        }}
      >
        <div
          style={{
            minHeight: "50px",
            borderBottom: "1px solid black",
            display: "flex",
            alignItems: "center",
            gap: "1em",
            padding: "0 8px",
            flexWrap: "wrap",
          }}
        >
          <div style={{ display: "flex", gap: "0.5em", alignItems: "center" }}>
            <Button size="compact-sm" onClick={() => setViewSettings(v => ({...v, scale_x: Math.max(0.02, v.scale_x / 1.1)}))}>-</Button>
            <div>scaleX {viewSettings.scale_x.toFixed(3)}</div>
            <Button size="compact-sm" onClick={() => setViewSettings(v => ({...v, scale_x: Math.min(1, v.scale_x * 1.1)}))}>+</Button>
          </div>
          <div style={{ display: "flex", gap: "0.5em", alignItems: "center" }}>
            <Button size="compact-sm" onClick={() => setViewSettings(v => ({...v, scale_y: Math.max(0.05, v.scale_y / 1.1)}))}>-</Button>
            <div>scaleY {viewSettings.scale_y.toFixed(3)}</div>
            <Button size="compact-sm" onClick={() => setViewSettings(v => ({...v, scale_y: Math.min(2, v.scale_y * 1.1)}))}>+</Button>
          </div>
          <Button size="compact-sm" variant="light" onClick={() => setViewSettings({ scale_x: 0.125, scale_y: 0.25, offset_x: 0, offset_y: 0 })}>リセット</Button>
        </div>
        <div style={{ position: "relative", flex: "1" }}>
          <DiagramViewer viewSettings={viewSettings} />
        </div>
      </div>
    </>
  );
}

export class DiagramViewerExtension implements WeaverailExtension {
  id: string = "weaverail.core.diagram-viewer";
  metadata = { name: "コア拡張機能", description: "" };
  activate(api: WeaverailApi) {
    api.ui.registerPanel({
      id: "weaverail.diagram-viewer.main-panel",
      label: "ダイヤグラム",
      slot: "main",
      render: function (): React.ReactNode {
        return <Editor />;
      },
    });
  }
  deactivate(): void {}
}
