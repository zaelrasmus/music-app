import * as library from "$lib/api/library";
import * as playlists from "$lib/api/playlists";
import { toast } from "svelte-sonner";
import { SvelteSet } from "svelte/reactivity";
import { player } from "$lib/player.svelte";
import { trackStore } from "$lib/tracks.svelte";
import { selection } from "$lib/selection.svelte";
import { readSetting, writeSetting } from "$lib/settings.svelte";
import type { Direction, Sort } from "$lib/sorting";
import { playlistKind, type PlaylistKind } from "$lib/sidebar.svelte";

/**
 * How the playlist grid is ordered.
 *
 * A separate vocabulary from the track sort, because the questions differ: a
 * playlist has no artist, no duration and no upload date.
 */
export type PlaylistSort = "lastPlayed" | "mostPlayed" | "name" | "dateCreated";

export const PLAYLIST_GRID_SORTS: {
  id: PlaylistSort;
  label: string;
  asc: string;
  desc: string;
}[] = [
  {
    id: "lastPlayed",
    label: "Recently played",
    asc: "Longest ago first",
    desc: "Most recent first",
  },
  { id: "mostPlayed", label: "Most played", asc: "Least first", desc: "Most first" },
  { id: "name", label: "Name", asc: "A – Z", desc: "Z – A" },
  {
    id: "dateCreated",
    label: "Date created",
    asc: "Oldest first",
    desc: "Newest first",
  },
];

const GRID_SORT_IDS = PLAYLIST_GRID_SORTS.map((o) => o.id);

/** How the Playlists index draws them (refresh S38b, c): cards or rows. */
export type PlaylistsView = "grid" | "list";

const VIEWS: PlaylistsView[] = ["grid", "list"];

/** The index's Kind filter: every playlist, or one of the sidebar's kinds. */
export type KindFilter = "all" | PlaylistKind;

import type { Track } from "$lib/tracks.svelte";

/** One name that counts as a playlist's artist. */
export type ArtistRule = {
  artistKey: string;
  label: string;
  /**
   * The artist's own picture, found in the background after the rule was made.
   *
   * Null until it arrives, and null forever when the provider has nothing to
   * offer. Deliberately *not* a track thumbnail: that is one release's cover,
   * and standing it in for the artist puts an arbitrary song's artwork on a
   * collection of forty.
   */
  avatarUrl: string | null;
};

/** An artist present in the library, for the picker and the browse list. */
export type LibraryArtist = {
  artistKey: string;
  name: string;
  trackCount: number;
  source: string | null;
};

import type { Playlist } from "$lib/bindings/Playlist";
export type { Playlist } from "$lib/bindings/Playlist";

/**
 * Whether to draw it as a circle.
 *
 * One artist only. Two rules means two faces, and a circle showing one of
 * them would be a claim about identity nobody made.
 */
export function drawsAsArtist(playlist: Playlist) {
  return (playlist.artistRules?.length ?? 0) === 1;
}

import type { PlaylistDetail } from "$lib/bindings/PlaylistDetail";
export type { PlaylistDetail } from "$lib/bindings/PlaylistDetail";

type AddOutcome = { added: number; skipped: number };

/**
 * Playlists and the currently opened one.
 *
 * Playing a playlist deliberately goes through the ordinary queue: the ids in
 * display order become the queue, and each resolves through the same seam as
 * anything else. There is no playlist-specific playback path.
 */
class PlaylistStore {
  /** Every playlist as the core listed it, the ones waiting to be deleted included. */
  #all = $state<Playlist[]>([]);
  /**
   * Playlists deleted but still undoable: drawn nowhere, kept in the core
   * until their undo notice closes (`deleteLater`, as tags are).
   */
  #deleting = new SvelteSet<number>();
  /**
   * The playlists as every list shows them (the index, the sidebar, its
   * flyout and pins, the add-to menus): without the ones waiting to be deleted.
   */
  readonly playlists = $derived(
    this.#deleting.size === 0 ? this.#all : this.#all.filter((p) => !this.#deleting.has(p.id)),
  );
  /** The opened playlist, or null when showing the list. */
  open = $state<PlaylistDetail | null>(null);
  /**
   * The playlist being opened or shown, set the moment it is asked for.
   *
   * `open` only arrives after the core answers, so this is what says where
   * the user is going: the back and forward history reads it, which makes
   * "go to Playlists, open this one" in one gesture one step rather than two.
   * Re-running the open playlist's query leaves it as it was.
   */
  openId = $state<number | null>(null);
  loading = $state(false);

  /** Every artist in the library, for the rule picker and the browse list. */
  artists = $state<LibraryArtist[]>([]);

  /**
   * How the open playlist is ordered.
   *
   * `custom` is the playlist's own order and the only mode where dragging
   * means anything -- every other option is a view, and reordering is turned
   * off under one for the same reason it is turned off under a filter.
   */
  sort = $state<Sort>("custom");
  direction = $state<Direction>("asc");

  /** How the grid is ordered. Its own small vocabulary; see `PlaylistSort`. */
  gridSort = $state<PlaylistSort>("lastPlayed");
  /**
   * And which way round.
   *
   * Descending by default because every option here reads that way first:
   * most recently played, most played, newest. Name is the exception and
   * flips itself on selection.
   */
  gridDirection = $state<Direction>("desc");

  /** True while anything other than the playlist's own order is showing. */
  get sorted() {
    return this.sort !== "custom";
  }

  setSort(sort: Sort, direction: Direction) {
    this.sort = sort;
    this.direction = direction;
    void writeSetting("playlistSort", sort);
    void writeSetting("playlistSortDirection", direction);
    void this.refreshOpen();
  }

  async setGridSort(sort: PlaylistSort, direction?: Direction) {
    // Picking a new field resets the direction to the one that field reads
    // naturally: "Name ▾" meaning Z–A would be a strange thing to land on.
    const next = direction ?? (sort === "name" ? "asc" : "desc");

    this.gridSort = sort;
    this.gridDirection = next;
    await writeSetting("playlistGridSort", sort);
    await writeSetting("playlistGridDirection", next);
    await this.load();
  }

  async toggleGridDirection() {
    await this.setGridSort(
      this.gridSort,
      this.gridDirection === "asc" ? "desc" : "asc",
    );
  }

  /** Cards or rows on the Playlists index, remembered. */
  view = $state<PlaylistsView>("grid");

  setView(view: PlaylistsView) {
    this.view = view;
    void writeSetting("playlistsView", view);
  }

  /** Restores both persisted orders, and the index's view. */
  async restoreSorts() {
    this.sort = await readSetting<Sort>("playlistSort", "custom");
    this.direction = await readSetting<Direction>("playlistSortDirection", "asc");
    const gridSort = await readSetting<PlaylistSort>("playlistGridSort", "lastPlayed");
    const gridDirection = await readSetting<Direction>("playlistGridDirection", "desc");
    const view = await readSetting<PlaylistsView>("playlistsView", "grid");

    // Validated rather than trusted: the file is on disk and editable, and
    // the core refuses an order it does not know.
    this.gridSort = GRID_SORT_IDS.includes(gridSort) ? gridSort : "lastPlayed";
    this.gridDirection = gridDirection === "asc" ? "asc" : "desc";
    this.view = VIEWS.includes(view) ? view : "grid";
  }

  /** Filter over playlist *names*. Separate from the in-playlist filter. */
  listQuery = $state("");

  /**
   * Which kind of playlist the index shows (refresh S38a), not remembered.
   *
   * Read from the playlist itself (`playlistKind`), never stored: a new
   * playlist classifies itself and nothing needs maintaining.
   */
  kind = $state<KindFilter>("all");

  /** The name filter or the kind narrows the index. */
  get narrowing() {
    return this.listQuery.trim() !== "" || this.kind !== "all";
  }

  get visiblePlaylists() {
    const needle = this.listQuery.trim().toLowerCase();
    return this.playlists.filter((playlist) => {
      if (this.kind !== "all" && playlistKind(playlist) !== this.kind) return false;
      if (!needle) return true;
      return (
        playlist.name.toLowerCase().includes(needle) ||
        playlist.artistRules?.some((rule) =>
          rule.label.toLowerCase().includes(needle),
        )
      );
    });
  }

  async loadArtists() {
    try {
      this.artists = await playlists.listLibraryArtists();
    } catch (e) {
      toast.error(String(e));
    }
  }

  /**
   * Makes an artist one of the names a playlist fills itself from.
   *
   * The list is reloaded as well as the open playlist: a rule changes the
   * track count and the shape of the row behind this screen.
   */
  async addArtistRule(playlistId: number, label: string) {
    try {
      await playlists.addPlaylistArtistRule(playlistId, label);
      await this.refreshOpen();
      await this.load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  /**
   * Files everything in a playlist in the library.
   *
   * The gesture an imported playlist needs: importing deliberately leaves its
   * tracks unclaimed, which keeps them out of the library *and* out of every
   * artist rule, since a rule only collects what you kept.
   */
  async addAllToLibrary(playlistId: number) {
    try {
      const filed = await playlists.addPlaylistToLibrary(playlistId);

      if (filed === 0) {
        toast.info("Everything here is already in your library.");
        return;
      }

      toast.success(
        `Added ${filed} ${filed === 1 ? "track" : "tracks"} to your library.`,
      );

      // The playlist rows now say "in library", the library list has grown,
      // and any artist rule naming these artists has just gained tracks.
      await this.refreshOpen();
      await this.load();
      await trackStore.load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async removeArtistRule(playlistId: number, artistKey: string) {
    try {
      await playlists.removePlaylistArtistRule(playlistId, artistKey);
      await this.refreshOpen();
      await this.load();
    } catch (e) {
      toast.error(String(e));
    }
  }

  /**
   * Creates a playlist that fills itself from this artist.
   *
   * The path from "I like this artist" to "here are their songs" in one
   * gesture -- which is the only reason the artist browse list exists.
   */
  async createFromArtist(artist: LibraryArtist) {
    try {
      const created = await playlists.createPlaylist(artist.name);
      await playlists.addPlaylistArtistRule(created.id, artist.name);
      await this.load();
      await this.openPlaylist(created.id);
    } catch (e) {
      toast.error(String(e));
    }
  }

  async load() {
    try {
      this.#all = await playlists.listPlaylists(this.gridSort, this.gridDirection);
    } catch (e) {
      toast.error(String(e));
    }
  }

  /**
   * Filter applied *within* the opened playlist.
   *
   * Deliberately separate from the library's filter: narrowing a playlist and
   * narrowing the library are different questions, and having one clobber the
   * other when you navigate between them would be surprising.
   */
  query = $state("");
  selectedTagIds = $state<number[]>([]);
  mode = $state<"all" | "any">("all");

  #debounce: ReturnType<typeof setTimeout> | undefined;

  get filtering() {
    return this.query.trim() !== "" || this.selectedTagIds.length > 0;
  }

  async openPlaylist(playlistId: number) {
    this.openId = playlistId;
    this.loading = true;
    try {
      const open = await playlists.getPlaylist(playlistId, this.query.trim() === "" ? null : this.query, this.selectedTagIds, this.mode, this.sort, this.direction);
      // Closed, or another one opened, while this one was asked for: the
      // answer is no longer where the user is.
      if (this.openId === playlistId) this.open = open;
    } catch (e) {
      toast.error(String(e));
      if (this.openId === playlistId) {
        this.open = null;
        this.openId = null;
      }
    } finally {
      this.loading = false;
      // Same rule as the library: a selection may not outlive its rows.
      selection.retain(this.open?.tracks.map((track) => track.id) ?? []);
    }
  }

  setQuery(query: string) {
    this.query = query;
    clearTimeout(this.#debounce);
    this.#debounce = setTimeout(() => this.reloadOpen(), 200);
  }

  toggleTag(tagId: number) {
    this.selectedTagIds = this.selectedTagIds.includes(tagId)
      ? this.selectedTagIds.filter((id) => id !== tagId)
      : [...this.selectedTagIds, tagId];
    this.reloadOpen();
  }

  setMode(mode: "all" | "any") {
    this.mode = mode;
    if (this.selectedTagIds.length > 1) this.reloadOpen();
  }

  clearFilters() {
    this.query = "";
    this.selectedTagIds = [];
    this.reloadOpen();
  }

  /** The tag filter only; the text filter stays. */
  clearTags() {
    if (this.selectedTagIds.length === 0) return;
    this.selectedTagIds = [];
    this.reloadOpen();
  }

  /** A tag being deleted leaves the filter. */
  dropTag(tagId: number) {
    if (!this.selectedTagIds.includes(tagId)) return;
    this.selectedTagIds = this.selectedTagIds.filter((id) => id !== tagId);
    this.reloadOpen();
  }

  /**
   * Songs taken out of a playlist and waiting for their undo notice to close,
   * as "playlist:track". Hidden from the page at once; the core removes them
   * only when the notice closes (`removeLater`).
   */
  #removing = new SvelteSet<string>();

  /**
   * The open playlist's songs as the page shows them: without the ones
   * waiting to be removed. Playing, numbering and dragging read this.
   */
  get shown(): Track[] {
    const open = this.open;
    if (!open) return [];
    if (this.#removing.size === 0) return open.tracks;
    return open.tracks.filter((t) => !this.#removing.has(`${open.playlist.id}:${t.id}`));
  }

  /**
   * Removes songs with Undo, as tags are deleted (`tagStore.deleteLater`):
   * gone from the page at once, removed for good once the notice closes.
   *
   * Not "remove now, add back on Undo": adding puts a song at the end and
   * makes a song an artist rule brought in a hand-added one, so it would not
   * come back as it was.
   */
  removeLater(playlistId: number, trackIds: number[], label: string) {
    const keys = trackIds.map((id) => `${playlistId}:${id}`);
    for (const key of keys) this.#removing.add(key);
    let settled = false;
    const commit = async () => {
      if (settled) return;
      settled = true;
      const still = trackIds.filter((id) => this.#removing.has(`${playlistId}:${id}`));
      if (still.length === 0) return;
      // Shown again if a remove fails: the song is still in the playlist then.
      try {
        for (const trackId of still) await playlists.removeTrackFromPlaylist(playlistId, trackId);
      } catch (e) {
        toast.error(String(e));
      } finally {
        await this.refreshOpen();
        for (const key of keys) this.#removing.delete(key);
      }
    };
    toast(label, {
      action: {
        label: "Undo",
        onClick: () => {
          settled = true;
          for (const key of keys) this.#removing.delete(key);
        },
      },
      onAutoClose: () => void commit(),
      onDismiss: () => void commit(),
    });
  }

  close() {
    this.open = null;
    this.openId = null;
    // A filter left over from the last playlist would silently hide tracks in
    // the next one.
    this.query = "";
    this.selectedTagIds = [];
  }

  /**
   * Re-runs the opened playlist's query only. Used while filtering.
   *
   * Not while another playlist is on its way: re-opening the one still shown
   * would undo that opening. The one coming carries the filters as they were
   * when it was asked for; a tag or sort changed during that load is shown
   * by the controls but not applied until the next reload.
   */
  private async reloadOpen() {
    if (this.open && this.open.playlist.id === this.openId) await this.openPlaylist(this.openId);
  }

  /**
   * Re-runs the opened playlist *and* the list.
   *
   * For mutations only: adding or removing a track changes the counts shown in
   * the list, which a filter keystroke does not.
   */
  private async refreshOpen() {
    await this.reloadOpen();
    await this.load();
  }

  async create(name: string) {
    try {
      const playlist = await playlists.createPlaylist(name);
      await this.load();
      return playlist;
    } catch (e) {
      toast.error(String(e));
      return null;
    }
  }

  async rename(playlistId: number, name: string) {
    try {
      await playlists.renamePlaylist(playlistId, name);
      await this.refreshOpen();
      return true;
    } catch (e) {
      toast.error(String(e));
      return false;
    }
  }

  /** Trimmed by the core; empty clears it. */
  async describe(playlistId: number, description: string) {
    try {
      await playlists.setPlaylistDescription(playlistId, description);
      await this.refreshOpen();
      return true;
    } catch (e) {
      toast.error(String(e));
      return false;
    }
  }

  /**
   * Gives the playlist artwork from a file on disk.
   *
   * The backend copies the image into the cover store and normalises it, so
   * nothing here depends on where the file was or how large it is.
   */
  async setCover(playlistId: number, path: string) {
    try {
      await library.setPlaylistCover(playlistId, path);
      await this.refreshOpen();
    } catch (e) {
      toast.error(String(e));
    }
  }

  /** Back to artwork generated from the playlist's name. */
  async clearCover(playlistId: number) {
    try {
      await library.clearPlaylistCover(playlistId);
      await this.refreshOpen();
    } catch (e) {
      toast.error(String(e));
    }
  }

  /**
   * Pins it to the sidebar, after the other pins, or takes it out. Both are
   * idempotent in the core, so a stale menu cannot move or break anything.
   * A ⋯ menu passes the name, to say what happened (the sidebar may be out
   * of sight); the flyout's toggle does not, its row moves where it is seen.
   */
  async setPinned(playlistId: number, pinned: boolean, name?: string) {
    try {
      if (pinned) await playlists.pinPlaylist(playlistId);
      else await playlists.unpinPlaylist(playlistId);
      if (name !== undefined) {
        toast.success(pinned ? `Pinned “${name}” to the sidebar` : `Unpinned “${name}”`);
      }
      await this.refreshOpen();
    } catch (e) {
      toast.error(String(e));
    }
  }

  /** The sidebar's pins, in pin order. */
  get pinned() {
    return this.playlists
      .filter((playlist) => playlist.pinned)
      .sort((a, b) => (a.pinPosition ?? 0) - (b.pinPosition ?? 0));
  }

  /**
   * Deletes a playlist with a way back, as tags are (`tagStore.deleteLater`):
   * it leaves every list at once and an undo notice says so; the delete runs
   * only when that notice closes, on its own or dismissed. Undo puts it back
   * untouched, in its place (it never left the core). Open, the page goes
   * back to the index; Undo does not reopen it. Names are not unique, so a
   * new playlist may take the name meanwhile. A window closed meanwhile
   * keeps the playlist.
   */
  deleteLater(playlist: Playlist) {
    const id = playlist.id;
    this.#deleting.add(id);
    if (this.openId === id) this.close();
    let settled = false;
    const commit = async () => {
      // Once: Undo, or the notice closing a second way, finds nothing to do.
      if (settled) return;
      settled = true;
      try {
        await playlists.deletePlaylist(id);
        this.#all = this.#all.filter((p) => p.id !== id);
      } catch (e) {
        // Shown again: it still exists, and hiding it until a restart would say otherwise.
        toast.error(String(e));
      } finally {
        this.#deleting.delete(id);
        await this.load();
      }
    };
    toast(`Deleted “${playlist.name}”`, {
      description: "The songs themselves stay.",
      action: {
        label: "Undo",
        onClick: () => {
          settled = true;
          this.#deleting.delete(id);
        },
      },
      onAutoClose: () => void commit(),
      onDismiss: () => void commit(),
    });
  }

  /**
   * Adds tracks, reporting what actually happened.
   *
   * Adding is idempotent, so "already there" is a normal outcome rather than a
   * failure — saying nothing would look like the click did not register.
   * `quiet` is for a picker that says "Added" in place (the playlist page's
   * Add songs): no notice per click there.
   */
  async addTracks(playlistId: number, trackIds: number[], quiet = false) {
    try {
      const outcome = await playlists.addTracksToPlaylist(playlistId, trackIds);

      if (quiet) {
        await this.refreshOpen();
        return;
      }

      const name =
        this.playlists.find((p) => p.id === playlistId)?.name ?? "playlist";

      if (outcome.added === 0) {
        toast.info(`Already in ${name}.`);
      } else {
        const suffix = outcome.skipped > 0 ? `, ${outcome.skipped} already there` : "";
        toast.success(`Added ${outcome.added} to ${name}${suffix}.`);
      }

      await this.refreshOpen();
    } catch (e) {
      toast.error(String(e));
    }
  }

  /** Moves a track to a new index. Positions are dense, so index == position. */
  async reorder(playlistId: number, trackId: number, newPosition: number) {
    try {
      await playlists.reorderPlaylistTrack(playlistId, trackId, newPosition);
      await this.refreshOpen();
    } catch (e) {
      toast.error(String(e));
    }
  }

  /** Plays the opened playlist as shown, starting at `startIndex`. */
  async play(startIndex = 0) {
    const shown = this.shown;
    if (!this.open || shown.length === 0) return;

    const playlistId = this.open.playlist.id;
    // The id, because the name alone cannot say which playlist this was.
    await player.playQueue(
      shown.map((t) => t.id),
      startIndex,
      this.open.playlist.name,
      { kind: "playlist", id: playlistId },
    );

    // Counted here rather than inferred from track history: playing a song
    // from the library that happens to sit in some playlist must not push that
    // playlist to the top of "recently played". Putting the list on is the
    // event, and this is where it happens.
    //
    // Not awaited before playback, and failure is silent: an ordering hint is
    // not worth delaying a play or interrupting one.
    await this.markPlayed(playlistId);
  }

  /**
   * Plays a playlist from the top without opening it (the index's Play,
   * refresh S38b): its own order, unfiltered, whatever the open page shows.
   */
  async playPlaylist(playlistId: number) {
    try {
      const detail = await playlists.getPlaylist(playlistId, null, null, null, "custom", "asc");
      if (detail.tracks.length === 0) return;
      await player.playQueue(
        detail.tracks.map((t) => t.id),
        0,
        detail.playlist.name,
        { kind: "playlist", id: playlistId },
      );
    } catch (e) {
      toast.error(String(e));
      return;
    }
    await this.markPlayed(playlistId);
  }

  private async markPlayed(playlistId: number) {
    try {
      await playlists.markPlaylistPlayed(playlistId);
      await this.load();
    } catch {
      // The grid keeps the order it had.
    }
  }
}

export const playlistStore = new PlaylistStore();
