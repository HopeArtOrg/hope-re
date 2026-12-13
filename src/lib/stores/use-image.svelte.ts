import { save } from "@tauri-apps/plugin-dialog";
import { writeFile } from "@tauri-apps/plugin-fs";
import { toast } from "svelte-sonner";

import { imageDimensions } from "$lib/image-dimensions";
import { t, useI18n } from "$lib/stores/use-i18n.svelte";

const ISO_REPLACE_REGEX = /[:.]/g;
export const MAX_IMAGE_BYTES = 64 * 1024 * 1024;

const IMAGE_PREFIX = /^data:image\/(png|jpeg|webp);base64,/;

function matchesHeader(type: string, header: string) {
  switch (type) {
    case "image/png":
      return header.startsWith("\x89PNG\r\n\x1A\n");
    case "image/jpeg":
      return header.startsWith("\xFF\xD8\xFF");
    case "image/webp":
      return header.startsWith("RIFF") && header.startsWith("WEBP", 8);
    default:
      return false;
  }
}

function readImage(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      if (reader.result && !(reader.result instanceof ArrayBuffer)) resolve(reader.result);
      else reject(new Error("Invalid image data"));
    };

    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });
}

function decodeBytes(encoded: string) {
  if (Object.hasOwn(Uint8Array, "fromBase64")) return Uint8Array.fromBase64(encoded);

  const binary = atob(encoded);
  const bytes = new Uint8Array(binary.length);

  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);

  return bytes;
}

export function useImage(mode: "protection" | "watermark" = "protection", onReplace?: () => void) {
  const maxPixels = mode === "watermark" ? 16_777_216 : 33_554_432;
  let originalImage = $state<string | null>(null);
  let fullscreenOpen = $state<boolean>(false);

  let loading = $state(false);
  let uploadToken = 0;

  function publish(value: string | null) {
    if (originalImage !== null) onReplace?.();
    originalImage = value;
    fullscreenOpen = false;
    loading = false;
  }

  function withinLimits(width: number, height: number) {
    if (width <= 16_384 && height <= 16_384 && width * height <= maxPixels) return true;

    toast.error(t("image.tooLarge", { pixels: maxPixels.toLocaleString(useI18n().getLocale()) }));

    return false;
  }

  async function handleUpload(files: File[]) {
    const file = files[0];

    if (!file) return;

    const token = ++uploadToken;
    loading = false;

    if (file.size > MAX_IMAGE_BYTES) {
      toast.error(t("fileDropZone.maxSizeExceeded"));

      return;
    }

    if (!file.size || !["image/png", "image/jpeg", "image/webp"].includes(file.type)) {
      toast.error(t("image.failedLoad"));

      return;
    }

    loading = true;

    try {
      const dimensions = await imageDimensions(file);

      if (token !== uploadToken) return;

      if (!dimensions || !dimensions.width || !dimensions.height) {
        toast.error(t("image.failedLoad"));

        return;
      }

      if (!withinLimits(dimensions.width, dimensions.height)) return;

      const result = await readImage(file);

      if (token !== uploadToken) return;

      const preview = new Image();
      preview.src = result;
      await preview.decode();

      if (token !== uploadToken) return;

      const { naturalWidth: width, naturalHeight: height } = preview;

      if (!withinLimits(width, height)) return;

      publish(result);
      toast.success(t("image.loaded", { name: file.name }));
    } catch {
      if (token === uploadToken) toast.error(t("image.failedLoad"));
    } finally {
      if (token === uploadToken) loading = false;
    }
  }

  async function handleDownload(renderedImage: string | null, algorithm: string) {
    if (!renderedImage) return;

    try {
      const match = IMAGE_PREFIX.exec(renderedImage);

      if (!match || renderedImage.length === match[0].length) {
        toast.error(t("image.failedSave"));

        return;
      }

      const extension = match[1] === "jpeg" ? "jpg" : match[1];
      const bytes = decodeBytes(renderedImage.slice(match[0].length));

      if (!matchesHeader("image/" + match[1], String.fromCharCode(...bytes.subarray(0, 12)))) {
        toast.error(t("image.failedSave"));

        return;
      }

      const timestamp = new Date().toISOString().replace(ISO_REPLACE_REGEX, "-").slice(0, -5);
      const defaultPath = `protected-${algorithm}-${timestamp}.${extension}`;

      const filePath = await save({
        filters: [
          {
            name: t("image.filterName"),
            extensions: [extension],
          },
        ],
        defaultPath,
      });

      if (!filePath) return;

      await writeFile(filePath, bytes);
      toast.success(t("image.saved"));
    } catch (error) {
      toast.error(t("image.failedSave"));
      console.error("Save error:", error);
    }
  }

  function handleFullscreen() {
    fullscreenOpen = true;
  }

  function clear() {
    uploadToken++;
    loading = false;
    originalImage = null;
    fullscreenOpen = false;
  }

  return {
    get originalImage() {
      return originalImage;
    },
    set originalImage(value: string | null) {
      uploadToken++;
      publish(value);
    },
    get fullscreenOpen() {
      return fullscreenOpen;
    },
    set fullscreenOpen(value: boolean) {
      fullscreenOpen = value;
    },
    get loading() {
      return loading;
    },
    get hasImage() {
      return !!originalImage;
    },
    handleUpload,
    handleDownload,
    handleFullscreen,
    clear,
  };
}
