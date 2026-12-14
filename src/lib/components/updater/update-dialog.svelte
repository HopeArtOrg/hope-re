<script lang="ts">
  import { CircleArrowUpIcon, MinusIcon } from "@lucide/svelte";

  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { t } from "$lib/stores/use-i18n.svelte";
  import { useUpdater } from "$lib/stores/use-updater.svelte";
  import { parseMarkdown } from "$lib/utils";

  import UpdateStatus from "./update-status.svelte";

  const updater = useUpdater();
  let hasAutoOpened = false;

  const renderedNotes = $derived.by(() => {
    if (!updater.releaseNotes) return "";

    return parseMarkdown(updater.releaseNotes);
  });

  function openManualDownload() {
    window.open(updater.releaseUrl, "_blank", "noopener,noreferrer");
  }

  $effect(() => {
    if (updater.isUpdateAvailable && !hasAutoOpened) {
      hasAutoOpened = true;
      updater.openDialog();
    }
  });
</script>

<Dialog.Root
  open={updater.dialogOpen}
  onOpenChange={(open) => {
    if (!open) updater.dismiss();
  }}
>
  <Dialog.Content
    class="max-w-sm max-h-[85vh] flex flex-col overflow-hidden"
    showCloseButton={!updater.isActive}
  >
    {#if updater.isActive}
      <button
        onclick={() => updater.minimize()}
        class="absolute inset-e-4 top-4 rounded-lg opacity-50 transition-opacity hover:opacity-100 focus-visible:outline-hidden cursor-pointer"
        aria-label={t("updater.minimizeToDock")}
      >
        <MinusIcon class="size-4" />
      </button>
    {/if}

    <Dialog.Header class="shrink-0">
      <div class="flex items-center gap-3">
        <div class="p-2 rounded-lg bg-primary/10">
          <CircleArrowUpIcon class="size-4" />
        </div>
        <div>
          <Dialog.DialogTitle class="text-lg font-bold">
            {t("updater.newVersion")}
          </Dialog.DialogTitle>
          {#if updater.version}
            <p class="text-xs text-muted-foreground mt-0.5">v{updater.version}</p>
          {/if}
        </div>
      </div>
    </Dialog.Header>

    <div class="mt-4 min-h-0 flex-1 overflow-y-auto">
      {#if renderedNotes}
        <div class="rounded-lg border bg-card p-4">
          <p class="text-xs font-medium text-muted-foreground mb-2">{t("updater.whatsNew")}</p>
          <div class="release-notes text-sm leading-relaxed">
            {@html renderedNotes}
          </div>
        </div>
      {/if}
    </div>

    <div class="mt-4 shrink-0">
      <UpdateStatus
        status={updater.status}
        progress={updater.downloadProgress}
        failureKind={updater.failureKind}
        cause={updater.failureCause}
        releaseUrl={updater.releaseUrl}
        onRetry={() => updater.downloadAndInstall()}
        onManual={openManualDownload}
      />
    </div>

    <Dialog.Footer class="mt-4 shrink-0">
      {#if updater.isActive}
        <Button variant="outline" size="sm" onclick={() => updater.dismiss()}>
          {t("updater.minimizeToDock")}
        </Button>
      {:else}
        <Button variant="outline" size="sm" onclick={() => updater.dismiss()}>
          {t("updater.later")}
        </Button>
        <Button
          size="sm"
          onclick={() => updater.downloadAndInstall()}
          class="gap-2"
          disabled={updater.restartPending}
        >
          <CircleArrowUpIcon class="size-3.5" />
          {t("updater.update")}
        </Button>
      {/if}
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
