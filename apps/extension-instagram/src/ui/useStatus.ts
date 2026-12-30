import { useCallback, useEffect, useState } from "react";

import { type ExtensionStatus, sendRequest } from "../messaging/messages";

export type StatusState =
  | { readonly kind: "loading" }
  | { readonly kind: "loaded"; readonly status: ExtensionStatus }
  | { readonly kind: "failed"; readonly message: string };

function fetchStatus(): Promise<StatusState> {
  return sendRequest("status.get", null).then(
    (status) => ({ kind: "loaded", status }),
    (error: unknown) => ({
      kind: "failed",
      message: error instanceof Error ? error.message : String(error),
    }),
  );
}

export function useStatus(): { readonly state: StatusState; readonly reload: () => void } {
  const [state, setState] = useState<StatusState>({ kind: "loading" });

  useEffect(() => {
    let active = true;
    void fetchStatus().then((next) => {
      if (active) {
        setState(next);
      }
    });
    return () => {
      active = false;
    };
  }, []);

  const reload = useCallback(() => {
    setState({ kind: "loading" });
    void fetchStatus().then(setState);
  }, []);

  return { state, reload };
}
