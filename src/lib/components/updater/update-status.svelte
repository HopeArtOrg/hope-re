<script lang="ts">
  import type { UpdateFailureKind } from "$lib/queries/updater-errors";

  import { LoaderCircleIcon } from "@lucide/svelte";
  import { toast } from "svelte-sonner";

  import { Button } from "$lib/components/ui/button";
  import { Progress } from "$lib/components/ui/progress";
  import { t } from "$lib/stores/use-i18n.svelte";
  import { copyText } from "$lib/utils";

  type Props = {
    status: "idle" | "downloading" | "installing" | "installed" | "error";
    progress: number;
    failureKind: UpdateFailureKind | null;
    cause: string | null;
    checkError: string | null;
    releaseUrl: string;
    onRetry: () => void;
  };

  let { status, progress, failureKind, cause, checkError, releaseUrl, onRetry }: Props = $props();

  const failureMessages: Record<UpdateFailureKind, () => string> = {
    permission: () => t("updater.errorPermission"),
    "unsupported-platform": () => t("updater.errorUnsupportedPlatform"),
    staging: () => t("updater.errorStaging"),
    "stale-handle": () => t("updater.errorStaleHandle"),
    unknown: () => t("updater.errorUnknown"),
  };

  const failureMessage = $derived(failureMessages[failureKind ?? "unknown"]());

  async function copyLink() {
    const copied = await copyText(releaseUrl);

    if (copied) {
      toast.success(t("updater.linkCopied"));
    } else {
      toast.error(t("updater.linkCopyFailed"));
    }
  }
</script>

{#if checkError}
  <div class="space-y-2 rounded-lg border border-destructive/20 bg-destructive/10 p-3">
    <p class="text-sm text-destructive">{t("updater.checkFailed")}</p>
    <p class="text-xs text-muted-foreground break-words max-h-24 overflow-y-auto">{checkError}</p>
  </div>
{/if}

{#if status === "downloading"}
  <div class="space-y-2">
    <div
      class="flex items-center justify-between text-xs text-muted-foreground uppercase tracking-wider font-medium"
    >
      <span>{t("updater.downloadingLabel")}</span>
      <span class="tabular-nums opacity-60">{progress}%</span>
    </div>
    <Progress value={progress} class="h-1.5" />
  </div>
{:else if status === "installing"}
  <div class="flex items-center gap-2 text-sm text-muted-foreground">
    <LoaderCircleIcon class="size-4 animate-spin" />
    <span>{t("updater.installingLabel")}</span>
  </div>
{:else if status === "installed"}
  <p class="text-sm text-muted-foreground">{t("updater.installedRestart")}</p>
{:else if status === "error"}
  <div class="space-y-2 rounded-lg border border-destructive/20 bg-destructive/10 p-3">
    <p class="text-sm text-destructive">{failureMessage}</p>
    {#if cause}
      <p class="text-xs text-muted-foreground break-words max-h-24 overflow-y-auto">{cause}</p>
    {/if}
    <p class="select-all text-xs text-muted-foreground break-all">{releaseUrl}</p>
    <p class="text-xs text-muted-foreground">{t("updater.manualDownloadHint")}</p>
    <div class="flex gap-2">
      <Button size="sm" onclick={onRetry}>{t("updater.retry")}</Button>
      <Button variant="outline" size="sm" onclick={copyLink}>
        {t("updater.copyLink")}
      </Button>
    </div>
  </div>
{/if}
