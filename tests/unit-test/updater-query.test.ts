import { check } from "@tauri-apps/plugin-updater";
import { expect, it, vi } from "vitest";

import { fetchUpdate, markUpdateActive } from "$lib/queries/updater";

vi.mock("@tauri-apps/plugin-updater", () => ({ check: vi.fn() }));

it("keeps the first handle open until the next check resolves", async () => {
  const close = vi.fn();
  vi.mocked(check, { partial: true }).mockResolvedValueOnce({ close });
  await fetchUpdate();
  const next = Promise.withResolvers<null>();
  vi.mocked(check).mockReturnValueOnce(next.promise);
  const pending = fetchUpdate();
  await Promise.resolve();
  expect(close).not.toHaveBeenCalled();
  next.resolve(null);
  await pending;
  expect(close).toHaveBeenCalledOnce();
});

it("keeps an active download open across a check", async () => {
  const close = vi.fn();
  vi.mocked(check, { partial: true }).mockResolvedValueOnce({ close }).mockResolvedValueOnce(null);
  await fetchUpdate();
  markUpdateActive(true);

  try {
    await fetchUpdate();
    expect(close).not.toHaveBeenCalled();
  } finally {
    markUpdateActive(false);
  }
});

it("closes a superseded handle once the update is no longer active", async () => {
  const close = vi.fn();
  vi.mocked(check, { partial: true })
    .mockResolvedValueOnce({ close })
    .mockResolvedValueOnce({ close: vi.fn() });
  await fetchUpdate();
  markUpdateActive(true);
  await fetchUpdate();

  expect(close).not.toHaveBeenCalled();

  markUpdateActive(false);

  expect(close).toHaveBeenCalledOnce();
});
