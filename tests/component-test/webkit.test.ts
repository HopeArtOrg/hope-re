import { QueryClient } from "@tanstack/svelte-query";
import { render, waitFor } from "@testing-library/svelte";
import { createRawSnippet, tick } from "svelte";
import { afterEach, expect, it, vi } from "vitest";

import GlazeTab from "$lib/components/functions/glaze-tab/glaze-tab.svelte";

import Layout from "../../src/routes/+layout.svelte";

const { devtools, stub } = vi.hoisted(() => ({ devtools: vi.fn(), stub: vi.fn() }));

vi.mock("@tanstack/svelte-query-devtools", () => ({ SvelteQueryDevtools: devtools }));

vi.mock("@tauri-apps/plugin-os", () => ({ platform: () => "linux" }));

vi.mock("$lib/stores/use-theme.svelte", () => ({ useTheme: () => ({ initTheme: stub }) }));

vi.mock("$lib/stores/use-i18n.svelte", () => ({
  t: (key: string) => key,
  useI18n: () => ({ initLocale: stub }),
}));

vi.mock("$lib/components/ui/sonner", () => ({ Toaster: stub }));

vi.mock("$lib/queries", () => ({
  useInferenceCapabilities: () => ({}),
  useProtectImage: () => ({}),
}));

vi.mock("$lib/components", () => ({
  Header: stub,
  MinimizedDock: stub,
  ResourceDownloadGuard: stub,
  UpdateDialog: stub,
  BaseImagePlaceholder: stub,
  ImageFullscreenDialog: stub,
  ProtectionMenu: stub,
}));

vi.mock("@lucide/svelte", () => ({
  BrushIcon: stub,
  EraserIcon: stub,
  StickyNoteIcon: stub,
  ShieldIcon: stub,
  RotateCcwIcon: stub,
}));

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  vi.clearAllMocks();
});

it("passes the protection sliders through GlazeForm without ownership warnings", () => {
  vi.stubGlobal("matchMedia", () => new EventTarget());
  const warn = vi.spyOn(console, "warn");
  render(GlazeTab);
  expect(warn.mock.calls.flat().join(" ")).not.toContain("ownership_invalid_binding");
});

function renderLayout(language: string) {
  vi.spyOn(navigator, "language", "get").mockReturnValue(language);
  render(Layout, {
    children: createRawSnippet(() => ({ render: () => "<div></div>" })),
    data: { queryClient: new QueryClient() },
  });
}

it("skips devtools for the C locale", async () => {
  renderLayout("C");
  await tick();
  expect(devtools).not.toHaveBeenCalled();
});

it("keeps devtools for a valid regional language tag", async () => {
  renderLayout("ja-JP");
  await waitFor(() => expect(devtools).toHaveBeenCalled());
});
