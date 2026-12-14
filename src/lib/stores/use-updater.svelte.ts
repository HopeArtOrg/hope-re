import type { UpdateFailureKind } from "$lib/queries/updater-errors";

import { useQueryClient } from "@tanstack/svelte-query";
import { relaunch } from "@tauri-apps/plugin-process";
import { toast } from "svelte-sonner";

import { fetchUpdate, getCurrentUpdate, markUpdateActive, useCheckForUpdate } from "$lib/queries";
import { classifyUpdateError } from "$lib/queries/updater-errors";
import { t } from "$lib/stores/use-i18n.svelte";

const RELEASE_URL = "https://github.com/HopeArtOrg/hope-re/releases/latest";

let dialogOpen = $state<boolean>(false);
let downloadProgress = $state<number>(0);
let contentLength = $state<number>(0);
let downloadStatus = $state<"idle" | "downloading" | "installing" | "installed" | "error">("idle");
let failureCause = $state<string | null>(null);
let failureKind = $state<UpdateFailureKind | null>(null);
let restartPending = $state<boolean>(false);
let minimized = $state<boolean>(false);

export function useUpdater() {
  const checkQuery = useCheckForUpdate();
  const queryClient = useQueryClient();

  const update = $derived(checkQuery.data ?? null);
  const isUpdateAvailable = $derived(!!update);
  const isChecking = $derived(checkQuery.isFetching);
  const isDownloading = $derived(downloadStatus === "downloading");
  const isInstalling = $derived(downloadStatus === "installing");
  const isActive = $derived(isDownloading || isInstalling);
  const version = $derived(update?.version ?? null);
  const releaseNotes = $derived(update?.body ?? null);
  const error = $derived(failureCause);
  const checkError = $derived(checkQuery.isError ? String(checkQuery.error) : null);

  async function checkForUpdate(manual = false) {
    if (downloadStatus === "downloading" || downloadStatus === "installing") return;

    try {
      const result = await queryClient.fetchQuery({
        queryKey: ["updater-check"],
        queryFn: fetchUpdate,
        staleTime: 0,
      });

      if (result) {
        dialogOpen = true;
      } else if (manual) {
        toast.info(t("updater.latestVersion"));
      }
    } catch (e) {
      if (manual) {
        toast.error(t("updater.checkFailed"));
      }

      console.error("Update check failed:", e);
    }
  }

  async function downloadAndInstall() {
    const handle = getCurrentUpdate();

    if (!handle || downloadStatus === "downloading" || downloadStatus === "installing") return;

    downloadStatus = "downloading";
    downloadProgress = 0;
    contentLength = 0;
    failureCause = null;
    failureKind = null;
    restartPending = false;
    let downloaded = 0;

    markUpdateActive(true);

    try {
      await handle.downloadAndInstall((event) => {
        switch (event.event) {
          case "Started":
            contentLength = event.data.contentLength ?? 0;
            break;
          case "Progress":
            downloaded += event.data.chunkLength;
            downloadProgress =
              contentLength > 0 ? Math.round((downloaded / contentLength) * 100) : 0;
            break;
          case "Finished":
            downloadProgress = 100;
            break;
        }
      });

      downloadStatus = "installing";
      toast.success(t("updater.installedRestarting"));

      try {
        await relaunch();
      } catch (relaunchError) {
        restartPending = true;
        downloadStatus = "installed";
        console.error("Relaunch failed:", relaunchError);
      }
    } catch (e) {
      const message = e instanceof Error ? e.message : String(e);
      failureCause = message;
      failureKind = classifyUpdateError(message);
      downloadStatus = "error";
      toast.error(t("updater.updateFailed"));
      console.error("Update download/install failed:", e);
    } finally {
      markUpdateActive(false);
    }
  }

  async function retry() {
    if (failureKind === "stale-handle") {
      await checkForUpdate(true);
    }

    await downloadAndInstall();
  }

  function dismiss() {
    if (isActive) {
      minimized = true;
      dialogOpen = false;

      return;
    }

    dialogOpen = false;
    minimized = false;

    if (downloadStatus === "error") {
      downloadStatus = "idle";
      failureCause = null;
      failureKind = null;
    }
  }

  function minimize() {
    minimized = true;
    dialogOpen = false;
  }

  function restore() {
    minimized = false;
    dialogOpen = true;
  }

  function openDialog() {
    if (isUpdateAvailable) {
      dialogOpen = true;
    } else {
      void checkForUpdate(true);
    }
  }

  return {
    get isUpdateAvailable() {
      return isUpdateAvailable;
    },
    get isDownloading() {
      return isDownloading;
    },
    get isInstalling() {
      return isInstalling;
    },
    get isActive() {
      return isActive;
    },
    get isChecking() {
      return isChecking;
    },
    get version() {
      return version;
    },
    get releaseNotes() {
      return releaseNotes;
    },
    get downloadProgress() {
      return downloadProgress;
    },
    get status() {
      return downloadStatus;
    },
    get failureKind() {
      return failureKind;
    },
    get failureCause() {
      return failureCause;
    },
    get restartPending() {
      return restartPending;
    },
    get releaseUrl() {
      return RELEASE_URL;
    },
    get error() {
      return error;
    },
    get checkError() {
      return checkError;
    },
    get dialogOpen() {
      return dialogOpen;
    },
    get minimized() {
      return minimized;
    },
    downloadAndInstall,
    retry,
    dismiss,
    minimize,
    restore,
    openDialog,
  };
}
