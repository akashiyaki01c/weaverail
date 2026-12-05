import { listen, UnlistenFn } from "@tauri-apps/api/event";

export const WeaverailEventNames = [
  "script::executed",
  "station::added",
  "station::deleted",
  "station::renamed",
  "track::added",
  "track::deleted",
  "line::added",
  "line::deleted",
  "line::renamed",
  "segment::pushed",
  "segment::poped",
  "train_type::added",
  "train_type::deleted",
  "template_train::added",
  "template_train::deleted",
  "template_train_segment::pushed",
  "template_train_segment::poped",
  "timetable::added",
  "timetable::deleted",
  "train::added",
  "train::deleted",
  "train::order_changed",
] as const;

export type WeaverailEventName = (typeof WeaverailEventNames)[number];

export async function onAnyWeaverailEvent(
  handler: (event: WeaverailEventName) => void,
): Promise<() => void> {
  const unlistenFns = await Promise.all(
    WeaverailEventNames.map((eventName) =>
      listen(eventName, () => handler(eventName)),
    ),
  );
  return () => {
    for (const unlisten of unlistenFns as UnlistenFn[]) {
      unlisten();
    }
  };
}
