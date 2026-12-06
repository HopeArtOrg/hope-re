import { describe, expect, it } from "vitest";

import {
  algorithms,
  glazeStyles,
  MODEL_ALGO_SUFFIX,
  nightshadeTargets,
  qualityPresets,
} from "$lib/constants";

describe("protection presets", () => {
  it("keeps the three algorithms in order", () => {
    expect(algorithms.map((entry) => entry.value)).toEqual(["noise", "glaze", "nightshade"]);
  });

  it("keeps five glaze styles", () => {
    expect(glazeStyles).toHaveLength(5);
    expect(glazeStyles[0]?.value).toBe("abstract");
  });

  it("keeps eight nightshade targets", () => {
    expect(nightshadeTargets).toHaveLength(8);
    expect(nightshadeTargets.at(-1)?.value).toBe("abstract");
  });

  it("uses the model suffix expected by the downloader", () => {
    expect(MODEL_ALGO_SUFFIX).toBe("_algorithm.onnx");
  });

  it("keeps numeric quality presets in ascending order", () => {
    const values = qualityPresets.map((preset) => preset.value);

    expect(values).toEqual([...values].sort((a, b) => a - b));
  });
});
