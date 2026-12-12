import { expect, it, vi } from "vitest";

import { useProtection } from "$lib/stores/use-protection.svelte";

type Progress = { payload: { stage: string; percent: number } };

const { listen, translate } = vi.hoisted(() => ({
  listen: vi.fn(async (_name: string, _handler: (event: Progress) => void) => vi.fn()),
  translate: vi.fn((key: string) => key),
}));

vi.mock("@tauri-apps/api/event", () => ({ listen }));

vi.mock("$lib/stores/use-i18n.svelte", () => ({ t: translate }));

vi.mock("svelte-sonner", () => ({ toast: { info: vi.fn(), success: vi.fn() } }));

vi.mock("$lib/queries", () => ({
  buildProtectionSettings: vi.fn(),
  cancelProtection: vi.fn(),
  useProtectImage: () => ({
    reset: vi.fn(),
    mutateAsync: async () => {
      submission();
      const emit = listen.mock.calls[0][1];

      for (let percent = 0; percent < 100; percent++) {
        emit({ payload: { stage: "processing", percent } });
        expect(current.progress).toBe(percent);
        expect(current.progressMessage).toBe("protection.applying");
      }

      emit({ payload: { stage: "encoding", percent: 100 } });
      expect(current.progressMessage).toBe("protection.encoding");

      return { success: true, model_used: true };
    },
  }),
}));

const submission = vi.fn();

const current = useProtection();

it("translates a repeated processing stage once across 100 progress events", async () => {
  await current.handleProtect("image");
  await current.resetProgress();
  expect(translate.mock.calls.filter(([key]) => key === "protection.applying")).toHaveLength(1);
});

it("detaches a late listener without starting a cancelled job", async () => {
  const unsubscribe = vi.fn();
  submission.mockClear();
  const pending = Promise.withResolvers<typeof unsubscribe>();
  listen.mockReturnValueOnce(pending.promise);
  const state = useProtection();
  const work = state.handleProtect("A");
  await state.resetProgress();
  pending.resolve(unsubscribe);
  await work;
  expect(unsubscribe).toHaveBeenCalledOnce();
  expect(submission).not.toHaveBeenCalled();
  expect(state.progressStatus).toBe("idle");
});
