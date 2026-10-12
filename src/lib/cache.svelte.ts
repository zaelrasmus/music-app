import * as audio from "$lib/api/audio";
import * as playback from "$lib/api/player";
import { toast } from "svelte-sonner";
import { coreSettings } from "$lib/settings.svelte";

import type { CacheStats } from "$lib/bindings/CacheStats";

export type { CacheStats } from "$lib/bindings/CacheStats";

const MB = 1024 * 1024;

/** Offered sizes. Roughly 0.93 MB per minute, so 1 GB is about 18 hours. */
export const LIMIT_CHOICES = [
  { label: "256 MB", bytes: 256 * MB },
  { label: "1 GB", bytes: 1024 * MB },
  { label: "4 GB", bytes: 4096 * MB },
  { label: "16 GB", bytes: 16384 * MB },
];

export function formatBytes(bytes: number) {
  if (bytes < MB) return `${Math.round(bytes / 1024)} KB`;
  if (bytes < 1024 * MB) return `${Math.round(bytes / MB)} MB`;
  return `${(bytes / (1024 * MB)).toFixed(1)} GB`;
}

/**
 * The disposable copies of streamed audio.
 *
 * Deliberately visible and adjustable rather than sized automatically: how
 * much disk to spend is the user's call, and asking the OS how much is free
 * would mean taking on a dependency for a number people can just be shown.
 */
class CacheStore {
  /**
   * Whether to fetch a complete copy of tracks left part-way through.
   *
   * Off by default: it spends data the user cannot see being spent. The free
   * path -- the copy written while a track plays to its end -- happens either
   * way, so turning this off does not mean nothing is kept.
   */
  keepAbandoned = $state(false);
  /**
   * Tracks with a cached copy right now.
   *
   * Refetched rather than remembered: an entry can be evicted at any moment,
   * and showing a track as playable offline when it is not would be the same
   * silent wrongness the cache rules exist to prevent.
   */
  cachedIds = $state<Set<number>>(new Set());
  usedBytes = $state(0);
  limitBytes = $state(1024 * MB);
  busy = $state(false);

  private apply(stats: CacheStats) {
    this.usedBytes = stats.usedBytes;
    this.limitBytes = stats.limitBytes;
  }

  private async run(command: Promise<CacheStats>) {
    this.busy = true;
    try {
      this.apply(await command);
    } catch (e) {
      toast.error(String(e));
    } finally {
      this.busy = false;
    }
  }

  async refresh() {
    await this.run(audio.audioCacheStats());
    await this.refreshCached();
  }

  /** Cheap: one directory read and one query, not a lookup per row. */
  async refreshCached() {
    try {
      const ids = await audio.cachedTrackIds();
      this.cachedIds = new Set(ids);
    } catch {
      // Purely decorative. A failure here must not disturb playback.
    }
  }

  isCached(trackId: number) {
    return this.cachedIds.has(trackId);
  }

  async setKeepAbandoned(enabled: boolean) {
    this.keepAbandoned = enabled;
    try {
      await playback.setKeepAbandoned(enabled);
    } catch (e) {
      toast.error(String(e));
    }
  }

  /**
   * Reads back the limit and the abandoned-track choice.
   *
   * Nothing is pushed: the core restored both itself at startup, and saves
   * them when they change.
   */
  async restore() {
    await this.run(audio.audioCacheStats());
    this.keepAbandoned = (await coreSettings())?.keepAbandoned ?? false;
  }

  async setLimit(limitBytes: number) {
    await this.run(audio.setAudioCacheLimit(limitBytes));
  }

  async clear() {
    await this.run(audio.clearAudioCache());
    toast.success("Cache cleared. Downloads were not touched.");
  }
}

export const cacheStore = new CacheStore();
