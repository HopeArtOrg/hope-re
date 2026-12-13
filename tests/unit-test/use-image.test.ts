import { afterEach, describe, expect, it, vi } from "vitest";

import { useImage } from "$lib/stores/use-image.svelte";

describe("useImage", () => {
  it("starts without an image", () => {
    const image = useImage();

    expect(image.originalImage).toBeNull();
    expect(image.hasImage).toBe(false);
  });

  it("tracks the original image through the getter and setter", () => {
    const image = useImage();

    image.originalImage = "data:image/png;base64,canvas";

    expect(image.originalImage).toBe("data:image/png;base64,canvas");
    expect(image.hasImage).toBe(true);
  });

  it("clears the image and fullscreen state", () => {
    const image = useImage();

    image.originalImage = "data:image/png;base64,canvas";
    image.handleFullscreen();
    image.clear();

    expect(image.originalImage).toBeNull();
    expect(image.fullscreenOpen).toBe(false);
    expect(image.hasImage).toBe(false);
  });
});

const { save, writeFile, failed } = vi.hoisted(() => ({
  save: vi.fn(async () => "output.png"),
  writeFile: vi.fn(),
  failed: vi.fn(),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({ save }));

vi.mock("@tauri-apps/plugin-fs", () => ({ writeFile }));

vi.mock("svelte-sonner", () => ({ toast: { success: vi.fn(), error: failed } }));

afterEach(() => {
  vi.clearAllMocks();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

const png =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR4nGNg+A8AAQIBAEK+vGgAAAAASUVORK5CYII=";

const bytes = Uint8Array.from(atob(png), (c) => c.charCodeAt(0));
const url = "data:image/png;base64," + png;

it("writes local bytes without any fetch", async () => {
  vi.stubGlobal("fetch", vi.fn());
  await useImage().handleDownload(url, "glaze");
  expect(fetch).not.toHaveBeenCalled();
  expect(writeFile).toHaveBeenCalledWith("output.png", bytes);
});

it.each([
  "https://example.com",
  "data:image/svg+xml;base64,PHN2Zz4=",
  "data:image/png;base64,invalid!",
])("rejects invalid output %s before prompting", async (source) => {
  vi.stubGlobal("fetch", vi.fn());
  await useImage().handleDownload(source, "glaze");
  expect(save).not.toHaveBeenCalled();
  expect(fetch).not.toHaveBeenCalled();
  expect(failed).toHaveBeenCalledOnce();
});

it.each([
  new File([], "empty.png", { type: "image/png" }),
  new File(["<svg/>"], "fake.png", { type: "image/png" }),
  new File([bytes], "wrong.jpg", { type: "image/jpeg" }),
  new File([bytes], "unknown.svg", { type: "image/svg+xml" }),
])("rejects invalid input $name", async (file) => {
  const image = useImage();
  await image.handleUpload([file]);
  expect(failed).toHaveBeenCalledOnce();
  expect(image.originalImage).toBeNull();
});

it("skips reading oversized files", async () => {
  const file = new File([bytes], "large.png", { type: "image/png" });
  Object.defineProperty(file, "size", { value: 1024 ** 3 });
  const read = vi.spyOn(FileReader.prototype, "readAsDataURL");
  await useImage().handleUpload([file]);
  expect(read).not.toHaveBeenCalled();
  expect(failed).toHaveBeenCalledOnce();
});

it("only publishes successfully decoded images and ignores cleared uploads", async () => {
  const decode = vi.fn().mockRejectedValueOnce(new Error("corrupt")).mockResolvedValue(undefined);
  vi.stubGlobal(
    "Image",
    class {
      decode = decode;
      naturalWidth = 1;
      naturalHeight = 1;
    },
  );
  const file = new File([bytes], "art.png", { type: "image/png" });
  const image = useImage();
  await image.handleUpload([file]);
  expect(failed).toHaveBeenCalledOnce();
  expect(image.originalImage).toBeNull();
  await image.handleUpload([file]);
  expect(image.originalImage).toBe(url);
  const pending = image.handleUpload([file]);
  image.clear();
  await pending;
  expect(image.originalImage).toBeNull();
  expect(decode).toHaveBeenCalledTimes(2);
});

it.each([
  ["protection", 16385, 1, "33,554,432"],
  ["protection", 8192, 4097, "33,554,432"],
  ["watermark", 4096, 4097, "16,777,216"],
] as const)("reports the %s size limit for %i by %i", async (mode, width, height, limit) => {
  vi.stubGlobal(
    "Image",
    class {
      naturalWidth = width;
      naturalHeight = height;
      decode = vi.fn();
    },
  );
  const image = useImage(mode);
  await image.handleUpload([new File([bytes], "art.png", { type: "image/png" })]);
  expect(image.hasImage).toBe(false);
  expect(failed).toHaveBeenCalledWith(expect.stringContaining(limit));
});

function header(format: string, width: number, height: number) {
  const data = new Uint8Array(40);
  const view = new DataView(data.buffer);

  if (format === "png") {
    data.set(bytes.subarray(0, 33));
    view.setUint32(16, width);
    view.setUint32(20, height);

    return new File([data], "art.png", { type: "image/png" });
  }

  if (format === "jpeg") {
    data.set([255, 216, 255, 225, 0, 4, 1, 2, 255, 194, 0, 11, 8]);
    view.setUint16(13, height);
    view.setUint16(15, width);
    data.set([1, 1, 17, 0], 17);

    return new File([data], "art.jpg", { type: "image/jpeg" });
  }

  data.set(new TextEncoder().encode("RIFF    WEBP" + format));
  view.setUint32(4, 32, true);
  view.setUint32(16, format === "VP8X" ? 10 : 20, true);

  if (format === "VP8X") {
    view.setUint16(24, width - 1, true);
    view.setUint16(27, height - 1, true);
  } else if (format === "VP8L") {
    data[20] = 47;
    view.setUint32(21, (width - 1) | ((height - 1) << 14), true);
  } else {
    data.set([157, 1, 42], 23);
    view.setUint16(26, width, true);
    view.setUint16(28, height, true);
  }

  return new File([data], "art.webp", { type: "image/webp" });
}

for (const mode of ["protection", "watermark"] as const) {
  it.each(["png", "jpeg", "VP8X", "VP8L", "VP8 "])(
    `checks %s metadata before ${mode} preview`,
    async (format) => {
      const width = mode === "protection" ? 8192 : 4096;
      const decode = vi.fn();
      const read = vi.spyOn(FileReader.prototype, "readAsDataURL");
      vi.stubGlobal(
        "Image",
        class {
          decode = decode;
          naturalWidth = width;
          naturalHeight = 4096;
        },
      );
      const image = useImage(mode);
      await image.handleUpload([header(format, width, 4097)]);
      expect(read).not.toHaveBeenCalled();
      expect(decode).not.toHaveBeenCalled();
      expect(failed).toHaveBeenCalledWith(expect.stringContaining("16,384"));
      await image.handleUpload([header(format, width, 4096)]);
      expect(image.hasImage).toBe(true);
      expect(decode).toHaveBeenCalledOnce();
    },
  );
}

it.each([
  header("png", 16385, 1),
  header("jpeg", 0, 1),
  header("bad!", 1, 1),
  new File([bytes.subarray(0, 17)], "bad.png", { type: "image/png" }),
  new File([new Uint8Array([255, 216, 255, 225, 0, 0])], "bad.jpg", { type: "image/jpeg" }),
])("rejects oversized or malformed $name metadata before preview", async (file) => {
  const preview = vi.fn();
  vi.stubGlobal("Image", preview);
  await useImage().handleUpload([file]);
  expect(preview).not.toHaveBeenCalled();
  expect(failed).toHaveBeenCalledOnce();
});
