import * as library from "$lib/api/library";
import { toast } from "svelte-sonner";
import { SvelteMap, SvelteSet } from "svelte/reactivity";

import type { Tag } from "$lib/bindings/Tag";
export type { Tag } from "$lib/bindings/Tag";

/** A tag as it appears on a track: enough to draw a chip, and no more. */
export type TagRef = {
  id: number;
  name: string;
  color: string | null;
};

export type TrackTag = TagRef & {
  trackId: number;
  tagId: number;
};

/**
 * Tags, plus every (track, tag) pair in the library.
 *
 * The pairs are fetched wholesale rather than per row: chips are wanted on
 * every track, and one request for all of them beats one request per track.
 */
class TagStore {
  tags = $state<Tag[]>([]);
  /** trackId -> its tags, rebuilt whenever the pairs change. */
  byTrack = new SvelteMap<number, TagRef[]>();
  /** The colours the backend will accept, so the picker cannot offer others. */
  palette = $state<string[]>([]);
  /**
   * Tags deleted but still undoable: drawn nowhere, kept in the database
   * until their undo notice closes (`deleteLater`).
   */
  #pending = new SvelteSet<number>();

  /** The tags as the UI shows them: without the ones waiting to be deleted. */
  get shown(): Tag[] {
    return this.#pending.size === 0 ? this.tags : this.tags.filter((t) => !this.#pending.has(t.id));
  }

  async load() {
    try {
      const [tags, pairs] = await Promise.all([
        library.listTags(),
        library.listTrackTags(),
      ]);

      this.tags = tags;

      this.byTrack.clear();
      for (const pair of pairs) {
        const list = this.byTrack.get(pair.trackId) ?? [];
        list.push({ id: pair.tagId, name: pair.name, color: pair.color });
        this.byTrack.set(pair.trackId, list);
      }
    } catch (e) {
      toast.error(String(e));
    }
  }

  /** Fixed for the life of the process, so it is fetched once. */
  async loadPalette() {
    if (this.palette.length > 0) return;
    try {
      this.palette = await library.listTagColors();
    } catch (e) {
      console.debug("could not load the tag palette", e);
    }
  }

  forTrack(trackId: number): TagRef[] {
    const tags = this.byTrack.get(trackId) ?? [];
    return this.#pending.size === 0 ? tags : tags.filter((t) => !this.#pending.has(t.id));
  }

  /** Creates the tag if it does not exist, then attaches it. */
  /**
   * Puts one tag on many tracks.
   *
   * Sequential rather than parallel: the command creates the tag if it does
   * not exist, and forty at once would race to create forty of it.
   */
  async assignMany(trackIds: number[], name: string) {
    for (const trackId of trackIds) {
      await this.assign(trackId, name);
    }
  }

  async assign(trackId: number, name: string) {
    try {
      await library.assignTag(trackId, name);
      await this.load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  /** A tag on its own, no song yet (refresh S29d); a name already taken gives that tag back. */
  async create(name: string): Promise<Tag | null> {
    try {
      const tag = await library.createTag(name);
      // The name of a tag still waiting on its undo notice: wanting it again keeps it.
      this.#pending.delete(tag.id);
      await this.load();
      return tag;
    } catch (e) {
      toast.error(String(e));
      return null;
    }
  }

  async remove(trackId: number, tagId: number) {
    try {
      await library.removeTagFromTrack(trackId, tagId);
      await this.load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async rename(tagId: number, name: string) {
    try {
      await library.renameTag(tagId, name);
      await this.load();
      return true;
    } catch (e) {
      toast.error(String(e));
      return false;
    }
  }

  /**
   * Sets a tag's colour, or clears it with `null`.
   *
   * Reloads everything afterwards rather than patching the one row: the same
   * tag is drawn on every track that carries it, and those chips live in
   * `byTrack`, not in `tags`.
   */
  async setColor(tagId: number, color: string | null) {
    try {
      await library.setTagColor(tagId, color);
      await this.load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  /**
   * Deletes a tag with a way back (refresh S29d): it disappears at once, and
   * an undo notice says so. The delete itself runs only when that notice
   * closes, on its own or dismissed; Undo puts the tag back untouched, so
   * nothing has to be rebuilt -- its colour and every song carrying it stay
   * as they were. A window closed meanwhile keeps the tag.
   */
  deleteLater(tag: Tag) {
    this.#pending.add(tag.id);
    const commit = async () => {
      if (!this.#pending.has(tag.id)) return;
      // Shown again if the delete fails: the tag still exists then, and
      // hiding it until a restart would say otherwise.
      try {
        await this.destroy(tag.id);
      } finally {
        this.#pending.delete(tag.id);
      }
    };
    toast(`Deleted “${tag.name}”`, {
      description: "Taken off every song. The songs stay.",
      action: { label: "Undo", onClick: () => this.#pending.delete(tag.id) },
      onAutoClose: () => void commit(),
      onDismiss: () => void commit(),
    });
  }

  async destroy(tagId: number) {
    try {
      await library.deleteTag(tagId);
      await this.load();
    } catch (e) {
      toast.error(String(e));
    }
  }
}

export const tagStore = new TagStore();
