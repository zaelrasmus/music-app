import * as playback from "$lib/api/player";
import { on } from "$lib/api/ipc";
import type { QueueEntry } from "$lib/bindings/QueueEntry";
import { toast } from "svelte-sonner";

// Generated from the core: one row of the queue panel, and the whole panel.
export type { QueueEntry } from "$lib/bindings/QueueEntry";
export type { QueueState } from "$lib/bindings/QueueState";

/**
 * Mirrors the backend's two-tier queue.
 *
 * Nothing here is optimistic. Every mutation goes to the coordinator and the
 * panel redraws from the event it emits back, so what you see is always what
 * will actually play — the alternative is a list that briefly disagrees with
 * the player, which is exactly the bug this panel exists to prevent.
 */
class QueueStore {
  current = $state<QueueEntry | null>(null);
  manual = $state<QueueEntry[]>([]);
  upNext = $state<QueueEntry[]>([]);
  contextName = $state<string | null>(null);
  contextRemaining = $state(0);

  /** Whether the panel is showing. */
  open = $state(false);

  async listenForQueue() {
    const unlisten = await on("player-queue", (q) => {
      this.current = q.current;
      this.manual = q.manual;
      this.upNext = q.upNext;
      this.contextName = q.contextName;
      this.contextRemaining = q.contextRemaining;
    });

    // The coordinator only emits on change, so a panel mounting into an
    // already-running player would otherwise start empty.
    await this.refresh();

    return unlisten;
  }

  /** Sends a command; a refusal is the user's to see, not an exception's. */
  private async run(command: Promise<void>) {
    try {
      await command;
    } catch (e) {
      toast.error(String(e));
    }
  }

  /** Asks the coordinator to re-emit the current queue. */
  async refresh() {
    await this.run(playback.requestQueueState());
  }

  toggle() {
    this.open = !this.open;
  }

  /**
   * Plays a queued track, dropping whatever was queued ahead of it.
   *
   * What clicking the fourth item in a queue means: the three above it were
   * going to play first, and choosing the fourth is choosing not to hear them.
   */
  async playEntry(entryId: number) {
    await playback.playQueuedEntry(entryId);
  }

  /** Plays the nth row of "up next", counting from zero. */
  async playUpcoming(offset: number) {
    await playback.playUpcoming(offset);
  }

  async remove(entryId: number) {
    await this.run(playback.removeFromQueue(entryId));
  }

  async reorder(entryId: number, toIndex: number) {
    await this.run(playback.reorderQueue(entryId, toIndex));
  }

  async clear() {
    await this.run(playback.clearQueue());
  }
}

export const queueStore = new QueueStore();
