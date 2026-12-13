import type { ProtectionMenuProps, ProtectionProgressProps } from "$lib/components";
import type { ProtectionResult } from "$lib/queries";

import { listen } from "@tauri-apps/api/event";
import { toast } from "svelte-sonner";

import { buildProtectionSettings, cancelProtection, useProtectImage } from "$lib/queries";
import { t } from "$lib/stores/use-i18n.svelte";

type ProtectionProgress = {
  stage: string;
  tile_current: number;
  tile_total: number;
  iteration_current: number;
  iteration_total: number;
  percent: number;
};

export type ProtectionState = {
  algorithm: Exclude<ProtectionMenuProps["algorithm"], undefined>;
  glazeStyle: Exclude<ProtectionMenuProps["glazeStyle"], undefined>;
  nightshadeTarget: Exclude<ProtectionMenuProps["nightshadeTarget"], undefined>;
  intensity: number[];
  outputQuality: number[];
  renderQuality: number[];
};

const DEFAULTS: ProtectionState = {
  algorithm: "noise",
  glazeStyle: "abstract",
  nightshadeTarget: "dog",
  intensity: [30],
  outputQuality: [92],
  renderQuality: [75],
};

const SUCCESS_RESET_MS = 3000;
const ERROR_RESET_MS = 5000;

export function useProtection() {
  let algorithm = $state<ProtectionState["algorithm"]>(DEFAULTS.algorithm);
  let glazeStyle = $state<ProtectionState["glazeStyle"]>(DEFAULTS.glazeStyle);
  let nightshadeTarget = $state<ProtectionState["nightshadeTarget"]>(DEFAULTS.nightshadeTarget);
  let intensity = $state<number[]>(DEFAULTS.intensity);
  let outputQuality = $state<number[]>(DEFAULTS.outputQuality);
  let renderQuality = $state<number[]>(DEFAULTS.renderQuality);

  let progress = $state<number>(0);
  let progressStatus = $state<ProtectionProgressProps["status"]>("idle");
  let progressMessage = $state<string>("");
  let activeStage = $state<string | null>(null);

  const displayedMessage = $derived(
    activeStage === null ? progressMessage : stageMessage(activeStage),
  );

  let progressInterval: (() => void) | null = null;
  let resetTimer: ReturnType<typeof setTimeout> | null = null;
  let runId = 0;

  const mutation = useProtectImage();

  const isProcessing = $derived(progressStatus === "processing" || mutation.isPending);
  let output = $state.raw<ProtectionResult | null>(null);

  function stageMessage(stage: string): string {
    switch (stage) {
      case "loading":
        return t("protection.loadingModel");
      case "processing":
        return t("protection.applying", { algorithm: t(`algorithms.${algorithm}.label`) });
      case "encoding":
        return t("protection.encoding");
      case "complete":
        return t("protection.complete");
      default:
        return t("protection.processing");
    }
  }

  async function startProgressListener(currentRun: number) {
    stopProgressListener();

    const unlisten = await listen<ProtectionProgress>("protection-progress", (event) => {
      if (currentRun !== runId) return;

      const data = event.payload;
      progress = Math.round(data.percent);
      activeStage = data.stage;
    });

    if (currentRun !== runId) {
      unlisten();

      return;
    }

    progressInterval = unlisten;
  }

  function stopProgressListener() {
    activeStage = null;

    if (progressInterval) {
      progressInterval();
      progressInterval = null;
    }
  }

  async function handleProtect(imageBase64: string) {
    if (isProcessing) {
      return;
    }

    if (resetTimer) {
      clearTimeout(resetTimer);
      resetTimer = null;
    }

    const currentRun = ++runId;
    output = null;
    mutation.reset();
    progress = 0;
    progressStatus = "processing";
    progressMessage = t("protection.initializing");
    toast.info(t("protection.starting"));

    try {
      await startProgressListener(currentRun);

      if (currentRun !== runId) return;

      const settings = buildProtectionSettings({
        algorithm,
        glazeStyle,
        nightshadeTarget,
        intensity,
        outputQuality,
        renderQuality,
      });

      const result = await mutation.mutateAsync({
        imageBase64,
        settings,
      });

      if (currentRun !== runId) return;
      stopProgressListener();

      if (!result.success) {
        throw new Error(result.message);
      }

      output = result;
      progress = 100;
      progressMessage = t("protection.complete");
      progressStatus = "success";

      if (result.model_used) {
        toast.success(t("protection.success"));
      } else {
        toast.warning(t("protection.fallbackWarning"));
      }

      resetTimer = setTimeout(() => {
        if (progressStatus === "success") {
          progressStatus = "idle";
          progress = 0;
          progressMessage = "";
        }
      }, SUCCESS_RESET_MS);
    } catch (error) {
      if (currentRun !== runId) return;

      stopProgressListener();
      progress = 0;
      progressStatus = "error";
      const errorMessage = error instanceof Error ? error.message : String(error);
      progressMessage = errorMessage || t("protection.failedMessage");
      toast.error(t("protection.failedToast"));
      console.error("Protection error:", error);

      resetTimer = setTimeout(() => {
        if (progressStatus === "error") {
          progressStatus = "idle";
          progressMessage = "";
        }
      }, ERROR_RESET_MS);
    }
  }

  function resetSettings() {
    algorithm = DEFAULTS.algorithm;
    glazeStyle = DEFAULTS.glazeStyle;
    nightshadeTarget = DEFAULTS.nightshadeTarget;
    intensity = [...DEFAULTS.intensity];
    outputQuality = [...DEFAULTS.outputQuality];
    renderQuality = [...DEFAULTS.renderQuality];
  }

  async function resetProgress() {
    const pending = mutation.isPending;
    runId++;
    stopProgressListener();

    if (resetTimer) {
      clearTimeout(resetTimer);
      resetTimer = null;
    }

    progress = 0;
    progressStatus = "idle";
    progressMessage = "";
    output = null;
    mutation.reset();

    if (!pending) return;

    try {
      await cancelProtection();
    } catch (error) {
      console.error("Cancel protection error:", error);
    }
  }

  return {
    get algorithm() {
      return algorithm;
    },
    set algorithm(value: ProtectionState["algorithm"]) {
      algorithm = value;
    },
    get glazeStyle() {
      return glazeStyle;
    },
    set glazeStyle(value: ProtectionState["glazeStyle"]) {
      glazeStyle = value;
    },
    get nightshadeTarget() {
      return nightshadeTarget;
    },
    set nightshadeTarget(value: ProtectionState["nightshadeTarget"]) {
      nightshadeTarget = value;
    },
    get intensity() {
      return intensity;
    },
    set intensity(value: number[]) {
      intensity = value;
    },
    get outputQuality() {
      return outputQuality;
    },
    set outputQuality(value: number[]) {
      outputQuality = value;
    },
    get renderQuality() {
      return renderQuality;
    },
    set renderQuality(value: number[]) {
      renderQuality = value;
    },
    get progress() {
      return progress;
    },
    get progressStatus() {
      return progressStatus;
    },
    get progressMessage() {
      return displayedMessage;
    },
    get isProcessing() {
      return isProcessing;
    },
    get resultImage() {
      return output?.image_base64 ?? null;
    },
    get hasResult() {
      return !!output?.image_base64;
    },
    get modelUsed() {
      return output?.model_used ?? true;
    },
    handleProtect,
    resetSettings,
    resetProgress,
  };
}
