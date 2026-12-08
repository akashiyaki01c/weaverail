import { useCallback, useEffect, useState } from "react";
import { Button, Group, NumberInput, Select, Stack, Table, Text } from "@mantine/core";
import { WeaverailExtension } from "@weaverail/extensions";
import { WeaverailApi } from "@weaverail/api";
import { useExtensionManager } from "../app/src/ExtensionContext";
import { useSelection } from "../app/src/SelectionContext";
import { useProjectEvents } from "../app/src/useProjectEvents";
import type {
  LineSegment,
  Station,
  StopType,
  TemplateTrain,
  TemplateTrainSection,
  TemplateTrainSegment,
  TemplateTrainStation,
  Track,
} from "@weaverail/types";

export function TemplateTrainSegmentInspector() {
  const { manager } = useExtensionManager();
  const { selection } = useSelection();
  const trainId =
    selection?.kind === "template-train" ? selection.id : null;
  const trainName =
    selection?.kind === "template-train" ? selection.name : null;
  const [train, setTrain] = useState<TemplateTrain | null>(null);
  const [segments, setSegments] = useState<Record<string, LineSegment>>({});
  const [stations, setStations] = useState<Record<string, Station>>({});
  const [tracks, setTracks] = useState<Record<string, Track>>({});
  const [selectedSegmentId, setSelectedSegmentId] = useState<string | null>(null);
  const [runningTimeInput, setRunningTimeInput] = useState<number | string>(60);
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(async (selectedTrainId: string) => {
    const [trains, allSegments, allStations, allTracks] = await Promise.all([
      manager.api.data.getTemplateTrains(),
      manager.api.data.getSegments(),
      manager.api.data.getStations(),
      manager.api.data.getTracks(),
    ]);
    setTrain(trains[selectedTrainId] ?? null);
    setSegments(allSegments);
    setStations(allStations);
    setTracks(allTracks);
  }, [manager]);

  useEffect(() => {
    setTrain(null);
    if (trainId) void reload(trainId);
  }, [trainId, reload]);
  useProjectEvents(() => {
    if (trainId) void reload(trainId);
  });

  if (!trainId) {
    return (
      <Stack gap="xs">
        <strong>駅間一覧</strong>
        <Text c="dimmed">テンプレート列車一覧から列車を選択してください。</Text>
      </Stack>
    );
  }

  if (!train) {
    return (
      <Stack gap="xs">
        <strong>駅間一覧</strong>
        <Text c="dimmed">読み込み中...</Text>
      </Stack>
    );
  }

  const lastStationId =
    train.segments.length > 0
      ? train.segments[train.segments.length - 1].station.station_id
      : train.start_station.station_id;
  const firstStationId =
    train.segments.length > 0
      ? (train.segments[0].segment.is_reversed
          ? (segments[train.segments[0].segment.segment_id]?.end_station ?? train.start_station.station_id)
          : (segments[train.segments[0].segment.segment_id]?.start_station ?? train.start_station.station_id))
      : train.start_station.station_id;

  const addableSegments = Object.values(segments).filter((segment) =>
    segment.start_station === lastStationId ||
    segment.end_station === lastStationId,
  );
  const addableFrontSegments = Object.values(segments).filter((segment) =>
    segment.start_station === firstStationId ||
    segment.end_station === firstStationId,
  );

  const addSegment = async () => {
    if (!selectedSegmentId) return;
    const segment = segments[selectedSegmentId];
    if (!segment) return;

    const isReversed = segment.end_station === lastStationId;
    const nextStationId = isReversed
      ? segment.start_station
      : segment.end_station;
    const destinationTracks = Object.values(tracks).filter(
      (track) => track.station_id === nextStationId,
    );
    if (destinationTracks.length === 0) {
      setError("到着駅に番線がないため追加できません。");
      return;
    }

    const [segmentId, stationId] = await Promise.all([
      manager.api.ops.templateTrain.newTemplateTrainSegmentId(),
      manager.api.ops.templateTrain.newTemplateTrainStationId(),
    ]);
    const templateSegment: TemplateTrainSegment = {
      id: segmentId,
      segment_id: segment.id,
      is_reversed: isReversed,
      running_time: Number(runningTimeInput) || 0,
      properties: {},
    };
    const templateStation: TemplateTrainStation = {
      id: stationId,
      station_id: nextStationId,
      track_id: destinationTracks[0].id,
      stop_time: "Pass",
      properties: {},
    };
    try {
      setError(null);
      await manager.api.ops.templateTrain.addTemplateTrainSegment(
        train.id,
        templateSegment,
        templateStation,
      );
      await reload(train.id);
    } catch (e) { setError(String(e)); }
  };

  const addSegmentFront = async () => {
    if (!selectedSegmentId) return;
    const segment = segments[selectedSegmentId];
    if (!segment) return;

    const connects = segment.start_station === firstStationId || segment.end_station === firstStationId;
    if (!connects) {
      setError("選択した駅間は先頭に接続できません。");
      return;
    }
    const frontIsReversed = segment.start_station === firstStationId;
    const newFirstStationId = frontIsReversed ? segment.end_station : segment.start_station;
    const startTracks = Object.values(tracks).filter((track) => track.station_id === newFirstStationId);
    if (startTracks.length === 0) {
      setError("先頭側の駅に番線がないため追加できません。");
      return;
    }

    const [segmentId, stationId] = await Promise.all([
      manager.api.ops.templateTrain.newTemplateTrainSegmentId(),
      manager.api.ops.templateTrain.newTemplateTrainStationId(),
    ]);
    const templateSegment: TemplateTrainSegment = {
      id: segmentId,
      segment_id: segment.id,
      is_reversed: frontIsReversed,
      running_time: Number(runningTimeInput) || 0,
      properties: {},
    };
    const existingFirstStation = train.segments.length > 0 ? train.segments[0].station : train.start_station;
    const templateStation: TemplateTrainStation = {
      id: stationId,
      station_id: firstStationId,
      track_id: existingFirstStation.track_id,
      stop_time: existingFirstStation.stop_time ?? "Pass",
      properties: {},
    };
    try {
      setError(null);
      await manager.api.ops.templateTrain.pushFrontTemplateTrainSegment(train.id, templateSegment, templateStation);
      await reload(train.id);
    } catch (e) { setError(String(e)); }
  };

  const removeFront = async () => {
    try { setError(null); await manager.api.ops.templateTrain.popFrontTemplateTrainSegment(train.id); await reload(train.id); }
    catch (e) { setError(String(e)); }
  };

  const replaceSection = async (index: number, section: TemplateTrainSection) => {
    if (!selectedSegmentId) {
      setError("置換する駅間を上のセレクトで選択してください。");
      return;
    }
    const segment = segments[selectedSegmentId];
    if (!segment) return;
    const prevStationId = index === 0
      ? train.start_station.station_id
      : train.segments[index - 1].station.station_id;
    const targetStationId = section.station.station_id;

    let isReversed: boolean;
    if (segment.start_station === prevStationId && segment.end_station === targetStationId) {
      isReversed = false;
    } else if (segment.end_station === prevStationId && segment.start_station === targetStationId) {
      isReversed = true;
    } else {
      setError("選択した駅間はこの位置の前後駅に接続しません。");
      return;
    }

    const replacement: TemplateTrainSection = {
      segment: {
        ...section.segment,
        segment_id: segment.id,
        is_reversed: isReversed,
      },
      station: { ...section.station },
    };

    try {
      setError(null);
      await manager.api.ops.templateTrain.replaceTemplateTrainSegment(train.id, section.segment.id, replacement);
      await reload(train.id);
    } catch (e) { setError(String(e)); }
  };

  const removeBack = async () => {
    try { setError(null); await manager.api.ops.templateTrain.popBackTemplateTrainSegment(train.id); await reload(train.id); }
    catch (e) { setError(String(e)); }
  };

  const updateSection = async (
    index: number,
    section: TemplateTrainSection,
  ) => {
    try {
      setError(null);
      await manager.api.ops.templateTrain.updateTemplateTrainSection(train.id, index, section);
      await reload(train.id);
    } catch (e) { setError(String(e)); }
  };

  const setRunningTime = async (
    index: number,
    section: TemplateTrainSection,
    value: number | string,
  ) => {
    const nextValue = Number(value) || 0;
    await updateSection(index, {
      ...section,
      segment: { ...section.segment, running_time: nextValue },
    });
  };

  const setStopType = async (
    index: number,
    section: TemplateTrainSection,
    value: string | null,
  ) => {
    const current = typeof section.station.stop_time === "string" ? 30 : section.station.stop_time.Stop;
    const stopTime: StopType = value === "stop" ? { Stop: current || 30 } : "Pass";
    await updateSection(index, {
      ...section,
      station: { ...section.station, stop_time: stopTime },
    });
  };

  const setStopTimeValue = async (
    index: number,
    section: TemplateTrainSection,
    value: number | string,
  ) => {
    const sec = Number(value) || 0;
    await updateSection(index, {
      ...section,
      station: { ...section.station, stop_time: { Stop: sec } },
    });
  };

  const setTrack = async (
    index: number,
    section: TemplateTrainSection,
    trackId: string | null,
  ) => {
    if (!trackId) return;
    await updateSection(index, {
      ...section,
      station: { ...section.station, track_id: trackId },
    });
  };

  const updateStartStation = async (station: TemplateTrainStation) => {
    try {
      setError(null);
      await manager.api.ops.templateTrain.updateTemplateTrainStartStation(train.id, station);
      await reload(train.id);
    } catch (e) { setError(String(e)); }
  };

  const startStationTracks = Object.values(tracks).filter((t) => t.station_id === train.start_station.station_id);
  const startIsPass = typeof train.start_station.stop_time === "string";

  return (
    <Stack gap="sm">
      <strong>{trainName ?? "テンプレート列車"}</strong>
      {error && <Text c="red" size="sm" style={{ whiteSpace: "pre-wrap" }}>{error}</Text>}

      <Stack gap={4}>
        <Text size="sm" fw={600}>開始駅</Text>
        <Group align="end">
          <Select
            label="駅"
            data={Object.values(stations).map((s) => ({ value: s.id, label: s.name || s.id }))}
            value={train.start_station.station_id}
            disabled={train.segments.length > 0}
            onChange={(value) => {
              if (!value) return;
              const nextTracks = Object.values(tracks).filter((tr) => tr.station_id === value);
              void updateStartStation({
                ...train.start_station,
                station_id: value,
                track_id: nextTracks.some((tr) => tr.id === train.start_station.track_id)
                  ? train.start_station.track_id
                  : (nextTracks[0]?.id ?? train.start_station.track_id),
              });
            }}
          />
          <Select
            label="番線"
            data={startStationTracks.map((tr) => ({ value: tr.id, label: tr.name || tr.id }))}
            value={train.start_station.track_id}
            onChange={(value) => {
              if (!value) return;
              void updateStartStation({ ...train.start_station, track_id: value });
            }}
          />
          <Select
            label="停車"
            data={[{ value: "pass", label: "通過" }, { value: "stop", label: "停車" }]}
            value={startIsPass ? "pass" : "stop"}
            onChange={(value) => {
              const current = typeof train.start_station.stop_time === "string" ? 30 : train.start_station.stop_time.Stop;
              void updateStartStation({
                ...train.start_station,
                stop_time: value === "stop" ? { Stop: current || 30 } : "Pass",
              });
            }}
          />
          {!startIsPass && (
            <NumberInput
              label="停車秒"
              min={0}
              value={(train.start_station.stop_time as { Stop: number }).Stop}
              onChange={(value) => void updateStartStation({
                ...train.start_station,
                stop_time: { Stop: Number(value) || 0 },
              })}
            />
          )}
        </Group>
        {train.segments.length > 0 && (
          <Text size="xs" c="dimmed">区間があるため開始駅の変更はできません（番線・停車は変更できます）。</Text>
        )}
      </Stack>
      <Group grow>
        <Select
          label="追加/置換に使う駅間"
          placeholder="駅間を選択"
          data={Object.values(segments).map((segment) => ({
            value: segment.id,
            label: `${stations[segment.start_station]?.name ?? segment.start_station} - ${stations[segment.end_station]?.name ?? segment.end_station}`,
          }))}
          value={selectedSegmentId}
          onChange={setSelectedSegmentId}
        />
        <NumberInput
          label="運転時分"
          min={0}
          value={runningTimeInput}
          onChange={setRunningTimeInput}
        />
      </Group>
      <Group>
        <Button
          size="compact-sm"
          disabled={!selectedSegmentId || addableSegments.length === 0}
          onClick={() => void addSegment()}
        >
          末尾に追加
        </Button>
        <Button
          size="compact-sm"
          variant="light"
          disabled={!selectedSegmentId || addableFrontSegments.length === 0}
          onClick={() => void addSegmentFront()}
        >
          先頭に追加
        </Button>
      </Group>
      <Table>
        <Table.Thead>
          <Table.Tr>
            <Table.Th>順序</Table.Th>
            <Table.Th>駅間</Table.Th>
            <Table.Th>方向</Table.Th>
            <Table.Th>運転時分</Table.Th>
            <Table.Th>到着駅/番線</Table.Th>
            <Table.Th>停車</Table.Th>
            <Table.Th>操作</Table.Th>
          </Table.Tr>
        </Table.Thead>
        <Table.Tbody>
          {train.segments.map((section, index) => {
            const segment = segments[section.segment.segment_id];
            if (!segment) return null;
            const startName =
              stations[segment.start_station]?.name ?? segment.start_station;
            const endName =
              stations[segment.end_station]?.name ?? segment.end_station;
            const stationTracks = Object.values(tracks).filter((t) => t.station_id === section.station.station_id);
            const isPass = typeof section.station.stop_time === "string";
            return (
              <Table.Tr key={section.segment.id}>
                <Table.Td>{index + 1}</Table.Td>
                <Table.Td>
                  {section.segment.is_reversed
                    ? `${endName} - ${startName}`
                    : `${startName} - ${endName}`}
                </Table.Td>
                <Table.Td>
                  {section.segment.is_reversed ? "逆行" : "順行"}
                </Table.Td>
                <Table.Td>
                  <NumberInput
                    size="xs"
                    min={0}
                    value={section.segment.running_time}
                    onChange={(value) =>
                      void setRunningTime(index, section, value)
                    }
                  />
                </Table.Td>
                <Table.Td>
                  {stations[section.station.station_id]?.name ??
                    section.station.station_id}
                  <div>
                    <Select
                      size="xs"
                      mt={4}
                      data={stationTracks.map((t) => ({ value: t.id, label: t.name || t.id }))}
                      value={section.station.track_id}
                      onChange={(value) => void setTrack(index, section, value)}
                      placeholder="番線"
                    />
                  </div>
                </Table.Td>
                <Table.Td>
                  <Stack gap={4}>
                    <Select
                      size="xs"
                      data={[
                        { value: "pass", label: "通過" },
                        { value: "stop", label: "停車" },
                      ]}
                      value={isPass ? "pass" : "stop"}
                      onChange={(value) =>
                        void setStopType(index, section, value)
                      }
                    />
                    {!isPass && (
                      <NumberInput
                        size="xs"
                        min={0}
                        label="停車秒"
                        value={(section.station.stop_time as { Stop: number }).Stop}
                        onChange={(value) => void setStopTimeValue(index, section, value)}
                      />
                    )}
                  </Stack>
                </Table.Td>
                <Table.Td>
                  <Button size="xs" variant="light" onClick={() => void replaceSection(index, section)} disabled={!selectedSegmentId}>
                    選択駅間で置換
                  </Button>
                </Table.Td>
              </Table.Tr>
            );
          })}
        </Table.Tbody>
      </Table>
      {train.segments.length === 0 && (
        <Text c="dimmed">駅間がありません。</Text>
      )}
      <Group>
        <Button
          variant="light"
          size="compact-sm"
          disabled={train.segments.length === 0}
          onClick={() => void removeFront()}
        >
          先頭を削除
        </Button>
        <Button
          variant="light"
          color="red"
          size="compact-sm"
          disabled={train.segments.length === 0}
          onClick={() => void removeBack()}
        >
          末尾を削除
        </Button>
      </Group>
    </Stack>
  );
}

export class TemplateTrainSegmentInspectorExtension implements WeaverailExtension {
  id = "weaverail.core.template-train-segment-inspector";
  metadata = { name: "テンプレート列車駅間一覧", description: "" };
  activate(api: WeaverailApi) {
    api.ui.registerPanel({
      id: "weaverail.template-train-segment-inspector.inspector-panel",
      label: "駅間",
      slot: "inspector",
      render: () => <TemplateTrainSegmentInspector />,
    });
  }
  deactivate(): void {}
}
