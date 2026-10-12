import * as playback from "$lib/api/player";
import { on } from "$lib/api/ipc";
import { toast } from "svelte-sonner";
import type { RadioStatus } from "$lib/bindings/RadioStatus";
import { coreSettings } from "$lib/settings.svelte";

/**
 * What autoplay is doing, for the settings panel to show.
 *
 * Autoplay itself runs in the core: it fetches a station while a queue's last
 * track plays and starts it, as its own context, when the queue runs out on
 * its own. It used to run here, which meant the music only carried on while
 * this window was alive to decide it should. This store only mirrors the
 * switch and the core's `radio-status` reports.
 */
class RadioStore {
  /** Whether to keep playing when the queue runs out. */
  enabled = $state(false);
  /** A station is being fetched right now. */
  busy = $state(false);
  /** What the station in hand — or playing — was built around. */
  seededBy = $state<string | null>(null);

  async restore() {
    this.enabled = (await coreSettings())?.autoplayRadio ?? false;
    try {
      this.#apply(await playback.radioStatus());
    } catch (e) {
      console.debug("could not read the autoplay status", e);
    }
  }

  /** Subscribes to the core's autoplay reports. */
  async watch() {
    return on("radio-status", (status) => {
      this.#apply(status);
      // Sent once, on the report it happened in: the core keeps quiet about
      // the same problem at the end of every track after that.
      if (status.notice) toast(status.notice);
    });
  }

  async setEnabled(enabled: boolean) {
    this.enabled = enabled;
    try {
      await playback.setAutoplayRadio(enabled);
    } catch (e) {
      console.debug("could not change autoplay", e);
    }
  }

  #apply(status: RadioStatus) {
    this.busy = status.busy;
    this.seededBy = status.seededBy;
  }
}

export const radio = new RadioStore();
