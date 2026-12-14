import { render } from "@testing-library/svelte";
import { expect, it, vi } from "vitest";

import UpdateStatus from "$lib/components/updater/update-status.svelte";

const props = {
  progress: 42,
  failureKind: null,
  cause: null,
  releaseUrl: "https://github.com/HopeArtOrg/hope-re/releases/latest",
  onRetry: vi.fn(),
  onManual: vi.fn(),
};

it("shows download progress", () => {
  const view = render(UpdateStatus, { ...props, status: "downloading" });
  view.getByText("Downloading");
  view.getByText("42%");
});

it("explains permission failures and offers manual download and retry", () => {
  const view = render(UpdateStatus, {
    ...props,
    status: "error",
    failureKind: "permission",
    cause: "Failed to install package",
  });

  view.getByText("The installer needs permission to update the app.");
  view.getByText("Failed to install package");
  view.getByText(props.releaseUrl);
  view.getByRole("button", { name: "Retry" }).click();
  expect(props.onRetry).toHaveBeenCalledOnce();
});

it("renders nothing when idle", () => {
  const view = render(UpdateStatus, { ...props, status: "idle" });
  expect(view.container.children).toHaveLength(0);
});
