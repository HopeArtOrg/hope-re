import { describe, expect, it } from "vitest";

import {
  ACCEPT_AUDIO,
  ACCEPT_IMAGE,
  ACCEPT_VIDEO,
  BYTE,
  displaySize,
  GIGABYTE,
  KILOBYTE,
  MEGABYTE,
} from "$lib/components/ui/file-drop-zone";

describe("file size constants", () => {
  it("uses decimal byte multipliers", () => {
    expect(BYTE).toBe(1);
    expect(KILOBYTE).toBe(1000);
    expect(MEGABYTE).toBe(1_000_000);
    expect(GIGABYTE).toBe(1_000_000_000);
  });

  it("exposes the accepted image and media types", () => {
    expect(ACCEPT_IMAGE).toContain("image/png");
    expect(ACCEPT_IMAGE).toContain("image/webp");
    expect(ACCEPT_VIDEO).toBe("video/*");
    expect(ACCEPT_AUDIO).toBe("audio/*");
  });
});

describe("displaySize", () => {
  it("renders bytes below one kilobyte", () => {
    expect(displaySize(512)).toBe("512 B");
  });

  it("renders kilobytes below one megabyte", () => {
    expect(displaySize(1500)).toBe("2 KB");
  });

  it("renders megabytes below one gigabyte", () => {
    expect(displaySize(2_500_000)).toBe("3 MB");
  });

  it("renders gigabytes for large inputs", () => {
    expect(displaySize(3_500_000_000)).toBe("4 GB");
  });
});
