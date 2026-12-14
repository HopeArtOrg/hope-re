import type {
  fetchUpdate as fetchUpdateType,
  getCurrentUpdate as getCurrentUpdateType,
  markUpdateActive as markUpdateActiveType,
} from "$lib/queries/updater";

import { beforeEach, expect, it, vi } from "vitest";

type UpdaterQueries = {
  fetchUpdate: typeof fetchUpdateType;
  getCurrentUpdate: typeof getCurrentUpdateType;
  markUpdateActive: typeof markUpdateActiveType;
};

const mock = vi.hoisted(() => ({
  check: vi.fn(),
  fetchQuery: vi.fn(),
  success: vi.fn(),
  error: vi.fn(),
  info: vi.fn(),
  relaunch: vi.fn(),
  downloadAndInstall: vi.fn(),
  query: {
    data: { version: "2.6.2", body: "Notes" },
    isFetching: false,
    isError: false,
    error: null,
  },
}));

vi.mock("@tauri-apps/plugin-updater", () => ({ check: mock.check }));

vi.mock("@tauri-apps/plugin-process", () => ({ relaunch: mock.relaunch }));

vi.mock("svelte-sonner", () => ({
  toast: { success: mock.success, error: mock.error, info: mock.info },
}));

vi.mock("@tanstack/svelte-query", () => ({
  createQuery: () => mock.query,
  useQueryClient: () => ({ fetchQuery: mock.fetchQuery }),
}));

vi.mock("$lib/stores/use-i18n.svelte", () => ({ t: (key: string) => key }));

vi.mock("$lib/queries", async () => {
  const actual = await vi.importActual<UpdaterQueries>("$lib/queries/updater");

  return { ...actual, useCheckForUpdate: () => mock.query };
});

async function setup() {
  const { useUpdater } = await import("$lib/stores/use-updater.svelte");
  const queries = await import("$lib/queries/updater");

  return { updater: useUpdater(), ...queries };
}

async function seedUpdate() {
  const close = vi.fn();
  const handle = { close, downloadAndInstall: mock.downloadAndInstall };

  mock.check.mockResolvedValueOnce(handle);
  await (await import("$lib/queries/updater")).fetchUpdate();

  return handle;
}

beforeEach(() => {
  vi.resetModules();
  mock.check.mockReset();
  mock.fetchQuery.mockReset();
  mock.success.mockReset();
  mock.error.mockReset();
  mock.info.mockReset();
  mock.relaunch.mockReset();
  mock.downloadAndInstall.mockReset();
});

it("reports an installed update when only the relaunch fails", async () => {
  const { updater } = await setup();

  await seedUpdate();
  mock.downloadAndInstall.mockResolvedValue(undefined);
  mock.relaunch.mockRejectedValue(new Error("restart failed"));

  await updater.downloadAndInstall();

  expect(updater.status).toBe("installed");
  expect(updater.failureCause).toBeNull();
  expect(updater.restartPending).toBe(true);
  expect(mock.success).toHaveBeenCalledWith("updater.installedRestarting");
  expect(mock.error).not.toHaveBeenCalled();
});

it("classifies a failed download as an install failure", async () => {
  const { updater } = await setup();

  await seedUpdate();
  mock.downloadAndInstall.mockRejectedValue(new Error("The resource id is not valid"));

  await updater.downloadAndInstall();

  expect(updater.status).toBe("error");
  expect(updater.failureKind).toBe("stale-handle");
  expect(updater.failureCause).toBe("The resource id is not valid");
  expect(mock.error).toHaveBeenCalledWith("updater.updateFailed");
});

it("clears the active flag after a failure so the next check closes the old handle", async () => {
  const { updater, fetchUpdate } = await setup();
  const handle = await seedUpdate();

  mock.downloadAndInstall.mockRejectedValue(new Error("disk full"));
  await updater.downloadAndInstall();

  const next = { close: vi.fn(), downloadAndInstall: vi.fn() };

  mock.check.mockResolvedValueOnce(next);
  await fetchUpdate();

  expect(handle.close).toHaveBeenCalledOnce();
});
