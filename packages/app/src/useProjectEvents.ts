import { useEffect } from "react";
import { onAnyWeaverailEvent } from "@weaverail/api";

export function useProjectEvents(onChange: () => void) {
  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    void onAnyWeaverailEvent(() => {
      if (!disposed) onChange();
    }).then((fn) => {
      if (disposed) fn();
      else unlisten = fn;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [onChange]);
}
