import { render, screen, within } from "@testing-library/svelte";
import { expect, it, vi } from "vitest";

import UpdateDialog from "$lib/components/updater/update-dialog.svelte";
import { t } from "$lib/stores/use-i18n.svelte";

const { updater } = vi.hoisted(() => ({
  updater: {
    isUpdateAvailable: false,
    dialogOpen: true,
    isActive: false,
    status: "installed" as const,
    downloadProgress: 0,
    failureKind: null,
    failureCause: null,
    checkError: null,
    releaseUrl: "https://github.com/HopeArtOrg/hope-re/releases/latest",
    version: "2.6.2",
    releaseNotes: "## Changes",
    restartPending: false,
    openDialog: vi.fn(),
    dismiss: vi.fn(),
    minimize: vi.fn(),
    downloadAndInstall: vi.fn(),
    retry: vi.fn(),
  },
}));

vi.mock("$lib/stores/use-updater.svelte", () => ({ useUpdater: () => updater }));

it("keeps the update status and footer outside the release notes scroller", async () => {
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      unobserve() {}
      disconnect() {}
    },
  );

  render(UpdateDialog);

  const dialog = await screen.findByRole("dialog", { name: t("updater.newVersion") });
  const scrollers = [...dialog.querySelectorAll(".overflow-y-auto")];

  expect(scrollers).toHaveLength(1);
  expect(scrollers[0]).toContainElement(within(dialog).getByText(t("updater.whatsNew")));

  const status = within(dialog).getByText(t("updater.installedRestart"));
  const footer = within(dialog).getByRole("button", { name: t("updater.later") });

  expect(scrollers[0]).not.toContainElement(status);
  expect(scrollers[0]).not.toContainElement(footer);
});
