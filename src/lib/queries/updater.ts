import type { Update } from "@tauri-apps/plugin-updater";

import { createQuery } from "@tanstack/svelte-query";
import { check } from "@tauri-apps/plugin-updater";

let currentUpdate: Update | null = null;
let updateActive = false;

export function markUpdateActive(active: boolean) {
  updateActive = active;
}

export async function fetchUpdate(): Promise<Update | null> {
  const previous = currentUpdate;
  const update = await check();

  currentUpdate = update;

  if (previous && !updateActive) {
    try {
      await previous.close();
    } catch {}
  }

  return update;
}

export function useCheckForUpdate() {
  return createQuery(() => ({
    queryKey: ["updater-check"],
    queryFn: fetchUpdate,
    staleTime: 5 * 60 * 1000,
    gcTime: 10 * 60 * 1000,
    retry: 1,
    refetchOnWindowFocus: false,
  }));
}
