import { createMutation, QueryClient } from "@tanstack/svelte-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { tick } from "svelte";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

import GlazeTab from "$lib/components/functions/glaze-tab/glaze-tab.svelte";
import EmbedForm from "$lib/components/functions/watermark-tab/embed-form.svelte";
import ExtractForm from "$lib/components/functions/watermark-tab/extract-form.svelte";
import { useWatermarkState } from "$lib/stores/use-watermark-state.svelte";

const { processImage, stub, success, failure } = vi.hoisted(() => ({
  processImage: vi.fn(),
  stub: vi.fn(),
  success: vi.fn(),
  failure: vi.fn(),
}));

vi.mock("@tauri-apps/api/event", () => ({ listen: async () => stub }));

vi.mock("svelte-sonner", () => ({ toast: { info: stub, success, error: failure } }));

vi.mock("$lib/queries", () => ({
  useInferenceCapabilities: () => ({}),
  buildProtectionSettings: stub,
  cancelProtection: stub,
  useProtectImage: () => {
    const client = new QueryClient();

    return createMutation(
      () => ({ mutationFn: processImage }),
      () => client,
    );
  },
  useEmbedWatermark: () => ({ mutateAsync: processImage }),
  useExtractWatermark: () => ({ mutateAsync: processImage }),
}));

vi.mock("$lib/components", async () => ({
  BaseImagePlaceholder: (await import("$lib/components/main/image-placeholders/base-image.svelte"))
    .default,
  ImageFullscreenDialog: stub,
  RenderedImageActions: stub,
  ProtectionMenu: stub,
}));

vi.mock("@lucide/svelte", () => ({
  BrushIcon: stub,
  EraserIcon: stub,
  StickyNoteIcon: stub,
  ShieldIcon: stub,
  RotateCcwIcon: stub,
  BinaryIcon: stub,
  ChevronDownIcon: stub,
  KeyIcon: stub,
  LoaderCircleIcon: stub,
  ScanLineIcon: stub,
  StampIcon: stub,
  TypeIcon: stub,
  InfoIcon: stub,
  ShieldCheckIcon: stub,
  XIcon: stub,
}));

const png =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR4nGNg+A8AAQIBAEK+vGgAAAAASUVORK5CYII=";

const output = "data:image/png;base64," + png;
const decode = vi.fn();

beforeEach(() => {
  vi.stubGlobal("matchMedia", () => Object.assign(new EventTarget(), { matches: false }));
  vi.stubGlobal(
    "Image",
    class {
      decode = decode;
      naturalWidth = 1;
      naturalHeight = 1;
    },
  );
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.clearAllMocks();
  useWatermarkState().scannableImage = null;
});

async function upload(name: string) {
  const input = document.querySelector('input[type="file"]');

  if (!input) throw new Error("missing file input");
  const bytes = Uint8Array.from(atob(png), (c) => c.charCodeAt(0));
  const file = new File([bytes, name], name, { type: "image/png" });
  await fireEvent.change(input, { target: { files: [file] } });
}

const workflows = [
  {
    name: "Apply Ink",
    form: GlazeTab,
    result: { success: true, model_used: true, image_base64: output },
    displayed: () => screen.queryByAltText("Rendered Canvas"),
  },
  {
    name: "Sign Sheet",
    form: EmbedForm,
    result: output,
    displayed: () => screen.queryByAltText("Signed Canvas (Output)"),
  },
  {
    name: "Verify Sheet",
    form: ExtractForm,
    result: "verified text",
    displayed: () => screen.queryByText("verified text"),
  },
];

for (const { name, form, result, displayed } of workflows) {
  async function start() {
    render(form);
    await upload("A");
    const action = screen.getByRole("button", { name });
    await waitFor(() => expect(action).toBeEnabled());
    vi.useFakeTimers();
    await fireEvent.click(action);
    await vi.advanceTimersByTimeAsync(1600);
    vi.useRealTimers();
    expect(processImage).toHaveBeenCalledOnce();

    return action;
  }

  it(`${name} keeps A after a failed replacement and clears results on B`, async () => {
    processImage.mockResolvedValueOnce(result);
    const action = await start();
    await waitFor(() => expect(displayed()).toBeInTheDocument());
    const pending = Promise.withResolvers<void>();
    decode.mockReturnValueOnce(pending.promise);
    await upload("bad");
    await waitFor(() => expect(decode).toHaveBeenCalledTimes(2));
    expect(action).toBeDisabled();
    pending.reject(new Error("invalid"));
    await waitFor(() => expect(failure).toHaveBeenCalledOnce());
    expect(displayed()).toBeInTheDocument();
    expect(action).toBeEnabled();
    await upload("B");
    await waitFor(() => expect(success).toHaveBeenCalledWith("Loaded B"));
    expect(displayed()).toBeNull();
    expect(useWatermarkState().scannableImage).toBeNull();
  });

  it(`${name} ignores a late response for A after loading B`, async () => {
    const pending = Promise.withResolvers<unknown>();
    processImage.mockReturnValueOnce(pending.promise);
    await start();
    await upload("B");
    await waitFor(() => expect(success).toHaveBeenCalledWith("Loaded B"));
    success.mockClear();
    pending.resolve(result);
    await pending.promise;
    await vi.waitFor(() => expect(screen.getByRole("button", { name })).toBeEnabled());
    await tick();
    expect(displayed()).toBeNull();
    expect(success).not.toHaveBeenCalled();
    expect(useWatermarkState().scannableImage).toBeNull();
  });
}

for (const { name, form } of workflows.slice(1)) {
  it(`${name} abandons pending steps before submitting another image`, async () => {
    render(form);
    await upload("A");
    const action = screen.getByRole("button", { name });
    await waitFor(() => expect(action).toBeEnabled());
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    await fireEvent.click(action);
    await upload("B");
    await vi.waitFor(() => expect(success).toHaveBeenCalledWith("Loaded B"));
    await vi.advanceTimersByTimeAsync(1600);
    expect(processImage).not.toHaveBeenCalled();
    expect(action).toBeEnabled();
  });
}

it("does not send a pending signature into the scanner after switching forms", async () => {
  const pending = Promise.withResolvers<string>();
  processImage.mockReturnValueOnce(pending.promise);
  const { unmount } = render(EmbedForm);
  await upload("A");
  const action = screen.getByRole("button", { name: "Sign Sheet" });
  await waitFor(() => expect(action).toBeEnabled());
  vi.useFakeTimers();
  await fireEvent.click(action);
  await vi.advanceTimersByTimeAsync(1600);
  expect(processImage).toHaveBeenCalledOnce();
  unmount();
  pending.resolve(output);
  await pending.promise;
  await tick();
  expect(useWatermarkState().scannableImage).toBeNull();
});
