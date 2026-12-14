import { expect, it } from "vitest";

import { classifyUpdateError } from "$lib/queries/updater-errors";

it.each([
  ["Authentication failed or was cancelled", "permission"],
  ["Failed to install package", "permission"],
  ["Failed to install .deb package", "permission"],
  ["Permission denied", "permission"],
  ["OS error 13", "permission"],
  ["was not found in the response `platforms` object", "unsupported-platform"],
  ["None of the fallback platforms", "unsupported-platform"],
  ["unsupported OS", "unsupported-platform"],
  ["failed to create temporary directory", "staging"],
  ["binary for the current target not found in the archive", "staging"],
  ["no space left on device", "staging"],
  ["read-only file system", "staging"],
  ["cross-device link", "staging"],
  ["The resource id", "stale-handle"],
  ["The resource id: unsupported OS: Failed to install package", "permission"],
  ["network timeout", "unknown"],
])("classifies %s", (message, kind) => {
  expect(classifyUpdateError("Error: " + message.toUpperCase())).toBe(kind);
});
