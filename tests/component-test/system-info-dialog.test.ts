import { render, screen, waitFor, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";

import SystemInfoDialog from "$lib/components/header/system-info-dialog.svelte";
import { t } from "$lib/stores/use-i18n.svelte";

const refetch = vi.hoisted(() => vi.fn());

vi.mock("$lib/queries/system-info", () => ({
  useSystemInfo: () => ({
    data: {
      platform: { os: "Linux", hostname: "workstation".repeat(10) },
      cpu: "CPU",
      memory: "32 GB",
      gpu: "GPU",
      storage: "1 TB",
      app_version: "1.0.0",
    },
    dataUpdatedAt: 0,
    refetch,
  }),
}));

afterEach(() => {
  vi.unstubAllGlobals();
});

it("keeps the title and actions outside the keyboard-scrollable system details", async () => {
  let resize = () => {};

  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(callback: () => void) {
        resize = callback;
      }
      observe() {}
      disconnect() {}
    },
  );
  const user = userEvent.setup();
  render(SystemInfoDialog);
  await user.click(screen.getByRole("button", { name: t("header.systemInfo") }));

  const dialog = await screen.findByRole("dialog", { name: t("systemInfo.title") });
  const details = within(dialog).getByRole("region", { name: t("systemInfo.specs") });
  const refresh = within(dialog).getByRole("button", { name: t("systemInfo.checkAgain") });
  const close = within(dialog).getByRole("button", { name: t("window.close") });

  expect(dialog.className).toMatch(/max-h-\[.*dvh/);
  expect(details).toHaveClass("min-h-0", "overflow-y-auto", "wrap-anywhere");
  expect(details).toHaveTextContent("v1.0.0");
  expect(details).not.toContainElement(within(dialog).getByText(t("systemInfo.title")));
  expect(details).not.toContainElement(refresh);
  expect(details).not.toContainElement(close);
  Object.defineProperty(details, "clientHeight", { value: 300 });
  Object.defineProperty(details, "scrollHeight", { value: 400, configurable: true });
  resize();
  expect(details.tabIndex).toBe(0);

  details.focus();
  await user.tab();
  expect(refresh).toHaveFocus();
  await user.keyboard("{Enter}");
  expect(refetch).toHaveBeenCalledOnce();
  await user.tab();
  expect(close).toHaveFocus();
  Object.defineProperty(details, "scrollHeight", { value: 200 });
  resize();
  expect(details.tabIndex).toBe(-1);
  await user.keyboard("{Escape}");
  await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
});
