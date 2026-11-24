import * as storage from "$lib/api/storage";
import { on } from "$lib/api/ipc";
import { toast } from "svelte-sonner";
import { trackStore } from "$lib/tracks.svelte";
import { libraryView } from "$lib/library-view.svelte";

import type { JobState } from "$lib/bindings/JobState";
export type { JobState } from "$lib/bindings/JobState";

import type { Job } from "$lib/bindings/Job";
export type { Job } from "$lib/bindings/Job";

import type { Group } from "$lib/bindings/Group";
export type { Group } from "$lib/bindings/Group";
import type { Caching } from "$lib/bindings/Caching";
export type { Caching } from "$lib/bindings/Caching";
import type { Activity } from "$lib/bindings/Activity";
export type { Activity } from "$lib/bindings/Activity";

/** A batch and its tracks, as the panel shows it. */
export type GroupedJobs = {
  group: Group;
  jobs: Job[];
  done: number;
  failed: number;
};

/**
 * What the app is busy doing.
 *
 * Downloads used to be invisible: a menu item that either worked or produced a
 * toast several seconds later. That is survivable for one track and not for a
 * playlist, where the honest answer to "is it doing anything" was to watch the
 * library and wait.
 *
 * The title bar's downloads button, which listed all of this, is gone: the
 * user asked for the bar's space back and chose "just notifications" -- "a
 * failed download shows a toast. No place to watch progress or see the
 * list." So the only thing said aloud now is a failure (`announceFailures`);
 * the list is still kept, for the rows' spinners (`trackStore.isDownloading`)
 * and the library refresh when the queue empties.
 */
class DownloadStore {
  jobs = $state<Job[]>([]);
  groups = $state<Group[]>([]);
  caching = $state<Caching[]>([]);

  /** Which batches the user has expanded. Panel state, not app state. */
  expanded = $state<Set<number>>(new Set());

  /**
   * Failures the toast on screen is reporting, and that toast's id.
   *
   * Not state: nothing draws from them. A fresh id per toast, because a
   * closing toast lingers a moment before it unmounts and an update aimed at
   * its id then would vanish with it.
   */
  private failedBatch: Job[] = [];
  private failedToast = 0;

  private apply(activity: Activity) {
    const finished = this.pending;
    const before = new Map(this.jobs.map((job) => [job.id, job.state]));

    // Only a job seen queued or running and now failed is news. Jobs live in
    // the backend's memory, so a reloaded window reads back failures it may
    // already have announced; having never seen them pending, it stays quiet.
    // Job ids are never reused, so one failure is announced once.
    const failures = activity.jobs.filter((job) => {
      const was = before.get(job.id);
      return job.state === "failed" && (was === "queued" || was === "running");
    });

    this.jobs = activity.jobs;
    this.groups = activity.groups;
    this.caching = activity.caching;

    // A download changes what the library holds — the track becomes
    // `downloaded` and joins the library — and nothing else would notice.
    if (finished > 0 && this.pending === 0) {
      void trackStore.load();
      void libraryView.refresh();
    }

    if (failures.length > 0) this.announceFailures(failures);

    // Nothing lists finished jobs since the title bar's downloads button went,
    // and the core keeps them in memory until cleared: clear them once the
    // queue drains. A failure's toast keeps its own copy of the jobs for Retry.
    if (finished > 0 && this.pending === 0) void this.clearFinished();
  }

  /**
   * One toast for failures, however many.
   *
   * The worker runs one job at a time, so a playlist with no connection
   * fails track after track, seconds apart. Each one joins the toast already
   * showing -- "3 downloads failed" -- rather than stacking a toast per
   * track; a failure after it has closed starts a new one. Successes say
   * nothing.
   */
  private announceFailures(failures: Job[]) {
    if (this.failedBatch.length === 0) this.failedToast += 1;
    this.failedBatch = [...this.failedBatch, ...failures];

    const batch = this.failedBatch;
    const reasons = new Set(batch.map((job) => shortReason(job.error)));
    const reason = reasons.size === 1 ? [...reasons][0] : undefined;
    const reset = () => {
      if (this.failedBatch === batch) this.failedBatch = [];
    };

    toast.error(
      batch.length === 1
        ? `Couldn't download “${batch[0].title}”`
        : `${batch.length} downloads failed`,
      {
        id: `download-failed-${this.failedToast}`,
        description: reason,
        action: {
          label: "Retry",
          onClick: () => {
            // The action closes the toast without `onDismiss`.
            reset();
            void this.retry(batch);
          },
        },
        onDismiss: reset,
        onAutoClose: reset,
      },
    );
  }

  /**
   * Queues failed tracks again: a failed job no longer blocks its track.
   *
   * Through the command rather than `queueTrack`, so ten refusals are one
   * toast and not ten.
   */
  private async retry(jobs: Job[]) {
    const trackIds = [...new Set(jobs.map((job) => job.trackId))];
    let refused: string | null = null;
    let refusals = 0;

    for (const trackId of trackIds) {
      try {
        await storage.downloadTrack(trackId);
      } catch (e) {
        refused = String(e);
        refusals += 1;
      }
    }

    if (refusals === 1 && refused !== null) toast.error(refused);
    else if (refusals > 1) toast.error(`${refusals} downloads could not be queued again.`);
  }

  /** Work outstanding. Its emptying is what refreshes the library. */
  get pending() {
    return this.jobs.filter(
      (job) => job.state === "queued" || job.state === "running",
    ).length;
  }

  get running() {
    return this.jobs.find((job) => job.state === "running") ?? null;
  }

  get failed() {
    return this.jobs.filter((job) => job.state === "failed").length;
  }

  /** True when anything is happening at all, downloads or caching. */
  get busy() {
    return this.pending > 0 || this.caching.length > 0;
  }

  /** Jobs that belong to no batch, newest last. */
  get loose() {
    return this.jobs.filter((job) => job.groupId === null);
  }

  /**
   * Batches with their tracks and progress.
   *
   * Built here rather than in the component so the panel can stay a list of
   * rows: a group is one line until it is opened, which is the whole reason
   * fifty queued tracks are readable at all.
   */
  get grouped(): GroupedJobs[] {
    return this.groups.map((group) => {
      const jobs = this.jobs.filter((job) => job.groupId === group.id);
      return {
        group,
        jobs,
        done: jobs.filter((job) => job.state === "done").length,
        failed: jobs.filter((job) => job.state === "failed").length,
      };
    });
  }

  toggleGroup(id: number) {
    const next = new Set(this.expanded);
    if (!next.delete(id)) next.add(id);
    this.expanded = next;
  }

  listenForActivity() {
    return on("download-activity", (payload) => this.apply(payload));
  }

  async refresh() {
    try {
      this.apply(await storage.downloadActivity());
    } catch (e) {
      console.debug("could not read download activity", e);
    }
  }

  async queueTrack(trackId: number) {
    try {
      await storage.downloadTrack(trackId);
    } catch (e) {
      toast.error(String(e));
    }
  }

  /** Queues everything in a playlist that is not already on this device. */
  async queuePlaylist(playlistId: number) {
    try {
      const queued = await storage.downloadPlaylist(playlistId);
      toast.success(
        `Downloading ${queued} ${queued === 1 ? "track" : "tracks"} — one at a time.`,
      );
    } catch (e) {
      toast.error(String(e));
    }
  }

  async cancel(jobId: number) {
    try {
      await storage.cancelDownload(jobId);
    } catch (e) {
      toast.error(String(e));
    }
  }

  async clearFinished() {
    try {
      await storage.clearFinishedDownloads();
    } catch (e) {
      toast.error(String(e));
    }
  }
}

/**
 * A failure's reason, short enough for a toast.
 *
 * The backend's message can carry a tool's whole output; its first line is
 * the sentence, the rest is for a log.
 */
function shortReason(error: string | null): string | undefined {
  const line = error?.split("\n").find((part) => part.trim() !== "")?.trim();
  if (!line) return undefined;
  return line.length > 140 ? `${line.slice(0, 139)}…` : line;
}

export const downloads = new DownloadStore();
