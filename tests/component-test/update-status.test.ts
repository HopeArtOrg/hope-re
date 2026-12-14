import { fireEvent, render, waitFor } from "@testing-library/svelte";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

import UpdateStatus from "$lib/components/updater/update-status.svelte";

const { success, error } = vi.hoisted(() => ({ success: vi.fn(), error: vi.fn() }));

vi.mock("svelte-sonner", () => ({ toast: { success, error } }));

const props = {
  progress: 42,
  failureKind: null,
  cause: null,
  checkError: null,
  releaseUrl: "https://github.com/HopeArtOrg/hope-re/releases/latest",
  onRetry: vi.fn(),
};

beforeEach(() => {
  success.mockClear();
  error.mockClear();
});

afterEach(() => {
  Reflect.deleteProperty(navigator, "clipboard");
  Reflect.deleteProperty(document, "execCommand");
});

it("shows download progress", () => {
  const view = render(UpdateStatus, { ...props, status: "downloading" });
  view.getByText("Downloading");
  view.getByText("42%");
});

it("explains permission failures and offers retry", () => {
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

it("shows a background check failure separately from an install failure", () => {
  const view = render(UpdateStatus, {
    ...props,
    status: "idle",
    checkError: "Error: network timeout",
  });

  view.getByText("Failed to check for updates");
  view.getByText("Error: network timeout");
});

it("copies the release link and confirms it", async () => {
  const writeText = vi.fn().mockResolvedValue(undefined);
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  const view = render(UpdateStatus, { ...props, status: "error", failureKind: "unknown" });

  await fireEvent.click(view.getByRole("button", { name: "Copy link" }));

  await waitFor(() => expect(writeText).toHaveBeenCalledWith(props.releaseUrl));
  await waitFor(() => expect(success).toHaveBeenCalledWith("Link copied"));
  expect(error).not.toHaveBeenCalled();
});

it("tells the user to select the link when copying fails", async () => {
  const writeText = vi.fn().mockRejectedValue(new Error("denied"));
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  const execCommand = vi.fn().mockReturnValue(false);
  Object.defineProperty(document, "execCommand", { value: execCommand, configurable: true });
  const view = render(UpdateStatus, { ...props, status: "error", failureKind: "unknown" });

  await fireEvent.click(view.getByRole("button", { name: "Copy link" }));

  await waitFor(() => expect(execCommand).toHaveBeenCalledOnce());
  await waitFor(() => expect(error).toHaveBeenCalledWith("Select the link text and copy it."));
  expect(success).not.toHaveBeenCalled();
});

it("renders nothing when idle", () => {
  const view = render(UpdateStatus, { ...props, status: "idle" });
  expect(view.container.children).toHaveLength(0);
});
