import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { SystemReport } from "./generated/SystemReport";

const REFRESH_INTERVAL_MS = 2000;

/** Polls the Rust core while the window exists. */
export function useSystemReport() {
  const [report, setReport] = useState<SystemReport>();
  const [error, setError] = useState<string>();

  useEffect(() => {
    let cancelled = false;
    let timer: number | undefined;

    async function refresh() {
      try {
        const next = await invoke<SystemReport>("system_report");
        if (cancelled) return;
        setReport(next);
        setError(undefined);
      } catch (cause) {
        if (cancelled) return;
        setError(String(cause));
      }
      // Scheduled after completion, so slow calls never pile up.
      timer = window.setTimeout(refresh, REFRESH_INTERVAL_MS);
    }

    void refresh();
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, []);

  return { report, error };
}
