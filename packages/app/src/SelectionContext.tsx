import { createContext, useContext, useMemo, useState } from "react";

export type WeaverailSelection =
  | { kind: "station"; id: string; name: string }
  | { kind: "track"; id: string; name: string; stationId: string }
  | { kind: "line"; id: string; name: string }
  | { kind: "train-type"; id: string; name: string }
  | { kind: "template-train"; id: string; name: string }
  | { kind: "timetable"; id: string; name: string }
  | { kind: "train"; id: string; name: string }
  | null;

interface SelectionContextValue {
  selection: WeaverailSelection;
  selectStation: (id: string, name: string) => void;
  selectTrack: (id: string, name: string, stationId: string) => void;
  selectLine: (id: string, name: string) => void;
  selectTrainType: (id: string, name: string) => void;
  selectTemplateTrain: (id: string, name: string) => void;
  selectTimetable: (id: string, name: string) => void;
  selectTrain: (id: string, name: string) => void;
  clearSelection: () => void;
}

const SelectionContext = createContext<SelectionContextValue | null>(null);

export function SelectionProvider({ children }: { children: React.ReactNode }) {
  const [selection, setSelection] = useState<WeaverailSelection>(null);

  const value = useMemo<SelectionContextValue>(
    () => ({
      selection,
      selectStation: (id, name) => setSelection({ kind: "station", id, name }),
      selectLine: (id, name) => setSelection({ kind: "line", id, name }),
      selectTrack: (id, name, stationId) => setSelection({ kind: "track", id, name, stationId }),
      selectTrainType: (id, name) => setSelection({ kind: "train-type", id, name }),
      selectTemplateTrain: (id, name) =>
        setSelection({ kind: "template-train", id, name }),
      selectTimetable: (id, name) => setSelection({ kind: "timetable", id, name }),
      selectTrain: (id, name) => setSelection({ kind: "train", id, name }),
      clearSelection: () => setSelection(null),
    }),
    [selection],
  );

  return (
    <SelectionContext.Provider value={value}>
      {children}
    </SelectionContext.Provider>
  );
}

export function useSelection(): SelectionContextValue {
  const context = useContext(SelectionContext);
  if (!context) {
    throw new Error("useSelection must be used within SelectionProvider");
  }
  return context;
}
