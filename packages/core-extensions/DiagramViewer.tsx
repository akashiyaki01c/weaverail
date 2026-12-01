import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "@weaverail/api";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useEffect, useMemo, useRef, useState } from "react";
import { LineSegmentId, ResultSvg, StationId, TrainId } from "@weaverail/types";
import { Button } from "@mantine/core";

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
  const outerRef = useRef<HTMLDivElement>(undefined);
  const svgRef = useRef<SVGElement>(undefined);
  const [timetableId, setTimetableId] = useState("");
  const [diagramViewSettingsId, setDiagramViewSettingsId] = useState("");
  const [svg, setSvg] = useState<ResultSvg>();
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
    console.log(max);

    return max;
  }, [warp]);

  const [timeRange, setTimeRange] = useState<[number, number]>([
    0,
    24 * 60 * 60,
  ]);
  const waiting = useRef(false);
  const [inited, setInited] = useState(false);
  const [selectedTrainId, setSelectedTrainId] = useState<TrainId>();

  useEffect(() => {
    (async () => {
      const project = await manager.api.data.getProject();
      console.log(project);
      const timetableId = Object.keys(project.railway.timetables)[0];
      setTimetableId(timetableId);

      const diagramViewSettingsId = Object.keys(project.views.diagram_views)[0];
      setDiagramViewSettingsId(diagramViewSettingsId);
      setSvg(
        await manager.api.data.getSvg(
          timetableId,
          diagramViewSettingsId,
          viewSettings,
          Math.max(0, timeRange[0] - 30 * 60),
          Math.max(0, timeRange[1] + 30 * 60),
        ),
      );
      const warp = await manager.api.data.getWarpCoords(diagramViewSettingsId);
      console.log("WARP: ", warp);
      setWarp(warp);

      const warpSta = await manager.api.data.getWarpStations(
        diagramViewSettingsId,
      );
      console.log("WARP_STA: ", warpSta);
      setWarpSta(warpSta);
      setInited(true);
    })();
  }, []);

  useEffect(() => {
    (async () => {
      if (!inited) {
        return;
      }
      setSvg(
        await manager.api.data.getSvg(
          timetableId,
          diagramViewSettingsId,
          viewSettings,
          Math.max(0, timeRange[0] - 30 * 60),
          Math.max(0, timeRange[1] + 30 * 60),
        ),
      );
    })();
  }, [timeRange]);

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

    const toTimeString = (num: number) => {
      const hour = Math.floor(num / 60 / 60);
      const minute = Math.floor(num / 60) % 60;
      const second = num % 60;
      return `${hour.toString().padStart(2, "0")}:${minute.toString().padStart(2, "0")}:${second.toString().padStart(2, "0")}`;
    };

    const outerRect = outerRef.current?.getBoundingClientRect();
    const svgRect = svgRef.current?.getBoundingClientRect();
    const startCoords = (outerRect?.x || 0) - (svgRect?.x || 0);
    const startTime = startCoords / viewSettings.scale_x;
    const endTime = startTime + (outerRect?.width || 0) / viewSettings.scale_x;
    console.log([toTimeString(startTime), toTimeString(endTime)]);
    setTimeRange([Math.floor(startTime), Math.ceil(endTime)]);

    setTimeout(() => {
      waiting.current = false;
    }, 50);
  };

  return (
    <>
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
                      stroke="black"
                      strokeWidth={selectedTrainId === t.train_id ? 4 : 2}
                      fill="none"
                      key={`${t.train_id}/}`}
                      d={t.path_string}
                      onClick={(e) => {
                        setSelectedTrainId(t.train_id);

                        const rect = e.currentTarget.getBoundingClientRect();
                        const rawY = e.clientY - rect.top;

                        let segment = "";
                        for (const key in warp) {
                          if (!Object.hasOwn(warp, key)) continue;

                          const element = warp[key as any];
                          if (
                            element.upper_y * viewSettings.scale_y <= rawY &&
                            rawY <= element.lower_y * viewSettings.scale_y
                          ) {
                            segment = key;
                            break;
                          }
                        }
                        console.log(segment);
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
            gap: "1em"
          }}
        >
          <div style={{ display: "flex", gap: "0.5em", alignItems: "center" }}>
            <Button size="compact-sm" onClick={() => setViewSettings(v => ({...v, scale_x: v.scale_x / 1.1}))}>-</Button>
            <div>scaleX</div>
            <Button size="compact-sm" onClick={() => setViewSettings(v => ({...v, scale_x: v.scale_x * 1.1}))}>+</Button>
          </div>
          <div style={{ display: "flex", gap: "0.5em", alignItems: "center" }}>
            <Button size="compact-sm" onClick={() => setViewSettings(v => ({...v, scale_y: v.scale_y / 1.1}))}>-</Button>
            <div>scaleY</div>
            <Button size="compact-sm" onClick={() => setViewSettings(v => ({...v, scale_y: v.scale_y * 1.1}))}>+</Button>
          </div>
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
