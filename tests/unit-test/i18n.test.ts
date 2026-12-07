import { describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/plugin-store", () => {
  return {
    LazyStore: class {
      async get() {
        return null;
      }

      async set() {
        return;
      }
    },
  };
});

import { dictionaries, isLocale, locales } from "$lib/i18n";
import { t, useI18n } from "$lib/stores/use-i18n.svelte";

function collectKeys(value: object, prefix = ""): string[] {
  return Object.entries(value).flatMap(([key, child]) => {
    const path = prefix ? `${prefix}.${key}` : key;

    if (typeof child === "object" && child !== null) {
      return collectKeys(child, path);
    }

    return [path];
  });
}

describe("locale dictionaries", () => {
  it("keeps every locale aligned with English", () => {
    const english = collectKeys(dictionaries.en).sort();

    for (const locale of locales) {
      expect(collectKeys(dictionaries[locale.value]).sort()).toEqual(english);
    }
  });

  it("accepts only supported locale codes", () => {
    expect(isLocale("en")).toBe(true);
    expect(isLocale("es")).toBe(true);
    expect(isLocale("ko")).toBe(true);
    expect(isLocale("ja")).toBe(true);
    expect(isLocale("fr")).toBe(false);
  });

  it("lists Spanish with its native label", () => {
    expect(locales).toContainEqual({ value: "es", label: "Español" });
  });

  it("lists Korean with its native label", () => {
    expect(locales).toContainEqual({ value: "ko", label: "한국어" });
  });
});

describe("t", () => {
  it("resolves a nested message", () => {
    expect(t("app.studioBadge")).toBe("Studio v2");
  });

  it("interpolates parameters", () => {
    expect(t("image.loaded", { name: "Canvas" })).toBe("Loaded Canvas");
  });

  it("falls back to the key for an unknown path", () => {
    expect(t("missing.key")).toBe("missing.key");
  });
});

describe("useI18n", () => {
  it("exposes the current locale", () => {
    expect(useI18n().getLocale()).toBe("en");
  });
});
