import { call } from "./ipc";

/**
 * Asks the core to replace a saved track's stored cover with the provider's
 * larger copy. Resolves to the new key when it did, null when nothing changed
 * (already sharp, not a provider cover, offline, or asked before this session).
 */
export const upgradeTrackCover = (trackId: number) =>
  call<string | null>("upgrade_track_cover", { trackId });
