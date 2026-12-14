export type UpdateFailureKind =
  | "permission"
  | "unsupported-platform"
  | "staging"
  | "stale-handle"
  | "unknown";

const permissionMarkers = [
  "authentication failed or was cancelled",
  "failed to install package",
  "failed to install .deb package",
  "permission denied",
  "os error 13",
];

const unsupportedPlatformMarkers = [
  "was not found in the response `platforms` object",
  "none of the fallback platforms",
  "unsupported os",
];

const stagingMarkers = [
  "failed to create temporary directory",
  "binary for the current target not found in the archive",
  "no space left",
  "read-only file system",
  "cross-device link",
];

const staleHandleMarkers = ["the resource id"];

function matchesAny(message: string, markers: string[]): boolean {
  return markers.some((marker) => message.includes(marker));
}

export function classifyUpdateError(message: string): UpdateFailureKind {
  const normalized = message.toLowerCase();

  if (matchesAny(normalized, permissionMarkers)) return "permission";

  if (matchesAny(normalized, unsupportedPlatformMarkers)) return "unsupported-platform";

  if (matchesAny(normalized, stagingMarkers)) return "staging";

  if (matchesAny(normalized, staleHandleMarkers)) return "stale-handle";

  return "unknown";
}
