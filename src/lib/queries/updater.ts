import type { Update } from "@tauri-apps/plugin-updater";

import { createQuery } from "@tanstack/svelte-query";
import { check } from "@tauri-apps/plugin-updater";

let currentUpdate: Update | null = null;
let pendingClose: Update | null = null;
let updateActive = false;

function closeUpdate(update: Update | null) {
  if (!update) return;

  try {
    void Promise.resolve(update.close()).catch(() => {});
  } catch {}
}

export function markUpdateActive(active: boolean) {
  updateActive = active;

  if (!active) {
    const pending = pendingClose;

    pendingClose = null;
    closeUpdate(pending);
  }
}

export function getCurrentUpdate(): Update | null {
  return currentUpdate;
}

export async function fetchUpdate(): Promise<Update | null> {
  const previous = currentUpdate;
  const update = await check();

  currentUpdate = update;

  if (previous && previous !== update) {
    if (updateActive) {
      pendingClose = previous;
    } else {
      closeUpdate(previous);
    }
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
