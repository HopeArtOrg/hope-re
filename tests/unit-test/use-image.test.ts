import { describe, expect, it } from "vitest";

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
