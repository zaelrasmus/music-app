import * as artistApi from "$lib/api/artist-page";
import * as library from "$lib/api/library";
import * as playback from "$lib/api/player";
import * as playlists from "$lib/api/playlists";
import * as providers from "$lib/api/providers";
import { toast } from "svelte-sonner";
import { nav } from "$lib/nav.svelte";
import { player } from "$lib/player.svelte";
import { trackStore } from "$lib/tracks.svelte";
import { libraryView } from "$lib/library-view.svelte";
import { playlistStore } from "$lib/playlists.svelte";
import { readSetting, writeSetting } from "$lib/settings.svelte";
import { SvelteMap, SvelteSet } from "svelte/reactivity";
import {
  ArtistPage,
  releaseKindLabel,
  type ArtistSource,
  type Release,
} from "$lib/artist-page.svelte";
import { catalogName } from "$components/search/format";

export type Provider = "youtube" | "soundcloud";

/**
 * A tab in the search picker.
 *
 * A superset of `Provider`: "ytmusic" is not a service and is never stored,
 * only a different way of asking YouTube. See `ProviderSearch.source`.
 */
export type SearchSource = Provider | "ytmusic";

/** What a search is looking for. */
export type SearchKind = "track" | "playlist" | "artist";

/** Every kind, in the chips' order: a kind a source cannot answer keeps its place. */
export const KINDS: readonly SearchKind[] = ["track", "playlist", "artist"];

export const KIND_LABELS: Record<SearchKind, string> = {
  track: "Songs",
  playlist: "Playlists",
  artist: "Artists",
};

const SOURCE_IDS: readonly SearchSource[] = ["ytmusic", "youtube", "soundcloud"];

/**
 * The list on screen: one request's source, kind and query, and its answer.
 *
 * Kept whole rather than as loose arrays, so what is shown never mixes one
 * request's kind with another's while the next answer is on its way.
 */
export type Answer = {
  source: SearchSource;
  kind: SearchKind;
  query: string;
  /** YT Music's rows name the album they are on (`release`); the others carry none. */
  tracks: (SearchResult & { release?: TrackRelease | null })[];
  collections: Collection[];
};

/** One entry in the provider picker, as the backend lists them. */
export type ProviderInfo = {
  id: Provider;
  name: string;
  /**
   * What this provider can be searched for.
   *
   * Sent by the backend rather than decided here, so the tabs on screen and
   * the searches that can actually run cannot drift apart.
   */
  kinds: SearchKind[];
};

/** A playlist or an artist, as a row in a result list. */
export type Collection = {
  provider: Provider;
  kind: SearchKind;
  url: string;
  title: string;
  uploader: string | null;
  itemCount: number | null;
  /** Followers or subscribers, for an artist. Never shown as zero. */
  followerCount: number | null;
  thumbnailUrl: string | null;
};

/** A collection the user is looking inside, with what it holds. */
export type OpenedCollection = {
  collection: Collection;
  tracks: SearchResult[];
  /**
   * Opened from an artist page: its catalogue (a YouTube Music album's rows
   * are square and count plays), what it is ("Album on YouTube Music") and
   * whose page Back returns to.
   */
  source?: ArtistSource;
  kindLine?: string;
  backTo?: string;
};

/** What a release card or a By release head knows: enough to open it, and to title it while it opens. */
export type ReleaseRef = Pick<Release, "id" | "title"> &
  Partial<Pick<Release, "kind" | "year" | "url" | "thumbnailUrl" | "trackCount">>;

import type { SearchResult } from "$lib/bindings/SearchResult";
import type { TrackRelease } from "$lib/bindings/TrackRelease";
export type { SearchResult } from "$lib/bindings/SearchResult";

/** One of the people a track is credited to. */
export type Artist = {
  name: string;
  /**
   * Their own page, when the provider names one for *them*.
   *
   * Null for a guest on a plain YouTube result: yt-dlp reports every credited
   * name but only the owning channel's URL. Searching for the name is the
   * honest fallback — inventing a URL would open the wrong artist.
   */
  url: string | null;
};

/**
 * The artists of one track, offered as a choice.
 *
 * A collaboration has no single answer to "whose is this", so the app stops
 * guessing and asks. `loading` is the seconds a plain YouTube result spends
 * fetching the credits it never had.
 */
export type ArtistChoice = {
  /** What the row said, so the dialog names the track it was opened from. */
  title: string;
  artists: Artist[];
  loading: boolean;
  error: string | null;
};

import type { ArtistLink } from "$lib/bindings/ArtistLink";
export type { ArtistLink } from "$lib/bindings/ArtistLink";

/**
 * Long enough that typing a few more characters cancels the previous attempt,
 * short enough not to feel laggy. yt-dlp itself takes ~4s, so this is about
 * not stacking searches rather than saving milliseconds.
 */
const DEBOUNCE_MS = 450;

/** How many recent searches are kept, newest first (port S12, B). */
const RECENTS = 8;
/** Answers kept for the session; the oldest goes first past this. */
const CACHE_LIMIT = 60;

/**
 * Plays from the Search page, logged in the history as played from search
 * ("Played from search" reads exactly those).
 *
 * The API's play with the search source, rather than `player.playQueue`, so a
 * failure reaches the caller. It also forgets the playlist that last started
 * playing, as `playQueue` does. Throws, so
 * each caller reports a failure its own way.
 */
export async function playFromSearch(trackIds: number[], startIndex: number, contextName: string) {
  player.playlistContext = null;
  await playback.playQueue(trackIds, startIndex, contextName, { kind: "search" });
}

function cacheKey(source: SearchSource, kind: SearchKind, query: string) {
  return `${source}|${kind}|${query.trim().toLowerCase()}`;
}

/** Stored recents, as far as they can be trusted: strings, trimmed, once each, at most `RECENTS`. */
function validRecents(raw: unknown): string[] {
  if (!Array.isArray(raw)) return [];
  const out: string[] = [];
  for (const entry of raw) {
    if (typeof entry !== "string") continue;
    const query = entry.trim();
    if (query === "" || out.some((q) => q.toLowerCase() === query.toLowerCase())) continue;
    out.push(query);
    if (out.length === RECENTS) break;
  }
  return out;
}

class ProviderSearchStore {
  /** Filled from the backend so the enum stays the single source of truth. */
  providers = $state<ProviderInfo[]>([]);
  /**
   * Which search is running, which is not the same as which service.
   *
   * "YT Music" and "YouTube" both reach YouTube and both store `youtube`
   * tracks — the schema allows no third value, and everything found either way
   * streams down the same path. They differ in what they *know*: the music
   * catalogue returns a title, an artist and a duration as separate fields,
   * while a plain search returns an upload title and whoever posted it. That
   * is the difference between a track filed under "Set It Off" and one filed
   * under "Music Terminal".
   *
   * Neither is the better search. The catalogue is tidier and misses things —
   * it will not find the Queen recording of Bohemian Rhapsody, and it happily
   * returns a re-upload credited to "Freddy Mercury". A plain search is
   * messier and reaches everything, including versions that were never
   * released. So this is a choice offered, not a default with a fallback.
   *
   * Remembered across restarts (`searchSource`, port S12) when the user
   * picks it; the kind is not, and opens on Songs.
   */
  source = $state<SearchSource>("ytmusic");

  /** Which service the current source actually talks to. */
  readonly provider = $derived<Provider>(
    this.source === "ytmusic" ? "youtube" : this.source,
  );

  query = $state("");
  /**
   * The answer on screen; null before anything was searched, or once the
   * field is cleared.
   *
   * Never cleared by a switch of source or kind (refresh S40i): the last
   * answer stays, dimmed, until the next one replaces it. Clearing it showed
   * an empty page for the seconds a search takes.
   */
  answer = $state<Answer | null>(null);
  /** The debounce is running: a request is coming. */
  pending = $state(false);
  /** A request is in flight. */
  searching = $state(false);
  error = $state<string | null>(null);
  /** What Retry does: the failed search again, or the failed opening. */
  #retry: (() => void) | null = null;

  /** Recent searches, newest first, remembered across restarts (`searchRecents`). */
  recents = $state<string[]>([]);

  /** The results' scroll when a playlist or artist was opened, px, for Back. */
  resultsScroll = 0;

  /**
   * Every answer of this session by source + kind + query (refresh S40e):
   * switching back is instant, with no request. Whether a result is in the
   * library is asked again each time one is shown (`#markFiled`).
   */
  #cache = new Map<string, Answer>();

  /**
   * Searches take seconds and finish out of order. Every request carries a
   * number and only the newest is allowed to write results, so a slow earlier
   * query cannot overwrite a fast later one.
   */
  #latestRequest = 0;
  #debounce: ReturnType<typeof setTimeout> | undefined;
  /** The user picked a source before the stored one was read: theirs wins. */
  #sourcePicked = false;

  /** Called once at startup: the providers, then the stored source and recents. */
  async loadProviders() {
    try {
      this.providers = await providers.listProviders();
    } catch (e) {
      toast.error(String(e));
    }
    await this.#restore();
  }

  async #restore() {
    const [source, recents] = await Promise.all([
      readSetting<unknown>("searchSource", null),
      readSetting<unknown>("searchRecents", []),
    ]);
    if (!this.#sourcePicked && SOURCE_IDS.includes(source as SearchSource)) {
      this.source = source as SearchSource;
    }
    // Searches run before the read keep their place at the front.
    this.recents = validRecents([...this.recents, ...validRecents(recents)]);
  }

  /** Pending or in flight: what is shown is dimmed, the field spins. */
  get busy() {
    return this.pending || this.searching;
  }

  /** Whether a source answers a kind (from the backend's `searchable_kinds`). */
  canSearch(source: SearchSource, kind: SearchKind) {
    return this.sources.find((s) => s.id === source)?.kinds.includes(kind) ?? kind === "track";
  }

  /** Why a kind's chip is disabled, for its tooltip (refresh S40c). */
  whyNot(kind: SearchKind) {
    const kinds = this.kinds.map((k) => KIND_LABELS[k].toLowerCase()).join(" and ");
    const elsewhere = this.sources.filter((s) => s.kinds.includes(kind)).map((s) => s.name);
    const where = elsewhere.length > 0 ? ` ${KIND_LABELS[kind]}: ${elsewhere.join(" or ")}.` : "";
    return `${this.providerName} searches ${kinds} only.${where}`;
  }

  /** The other sources that answer the kind on screen, for "Try …" (refresh S40d). */
  get alternatives() {
    return this.sources.filter((s) => s.id !== this.source && s.kinds.includes(this.kind));
  }

  /**
   * The tabs, with the music catalogue offered beside YouTube itself.
   *
   * Built from the backend's provider list rather than hardcoded, so a
   * provider that disappears takes its tab with it — and inserted rather than
   * appended, because "YT Music" and "YouTube" are two ways of searching the
   * same service and belong next to each other.
   */
  readonly sources = $derived.by(() => {
    const tabs: { id: SearchSource; name: string; kinds: SearchKind[] }[] = [];
    for (const provider of this.providers) {
      if (provider.id === "youtube") {
        // Tracks only. The catalogue has albums and artists behind different
        // filters, but nothing here reads them yet; its Playlists and
        // Artists chips stay on screen, disabled, saying where to find them.
        tabs.push({ id: "ytmusic", name: "YT Music", kinds: ["track"] });
      }
      tabs.push(provider);
    }
    return tabs;
  });

  get providerName() {
    return this.sources.find((s) => s.id === this.source)?.name ?? "YouTube";
  }

  /**
   * Switches service and re-runs the current query there (refresh S40b),
   * and remembers the choice.
   *
   * What was shown stays, dimmed, until the new answer arrives: the header's
   * meta still names the source it came from, so it never reads as the new
   * one's. A cached answer replaces it at once.
   */
  async setProvider(source: SearchSource) {
    if (source === this.source) return;

    this.#sourcePicked = true;
    this.source = source;
    void writeSetting("searchSource", source);
    this.#closeAll();
    this.error = null;

    // A provider that cannot be searched the current way falls back to
    // tracks, rather than leaving a chip selected that it does not offer.
    if (!this.kinds.includes(this.kind)) this.kind = "track";

    await this.searchNow();
  }

  /** Called on every keystroke. */
  queueSearch(query: string) {
    this.query = query;
    clearTimeout(this.#debounce);
    this.error = null;

    if (query.trim() === "") {
      // Abandon anything in flight so late results cannot repopulate a box
      // the user has just cleared.
      this.#latestRequest += 1;
      this.answer = null;
      this.pending = false;
      this.searching = false;
      return;
    }

    // Already answered this session: no wait at all.
    if (this.#cache.has(cacheKey(this.source, this.kind, query))) {
      this.pending = false;
      void this.search(query);
      return;
    }

    this.pending = true;
    this.#debounce = setTimeout(() => {
      this.pending = false;
      void this.search(query);
    }, DEBOUNCE_MS);
  }

  /** The result currently being saved, so its row can show progress. */
  saving = $state<string | null>(null);

  /**
   * Which results are in the library, keyed by `provider:remoteId`.
   *
   * Asked of the database after every search rather than remembered from this
   * session's own clicks. Remembering only the clicks was the bug: a track
   * added last week came back from a search looking exactly like one never
   * seen before, so the obvious move was to add it again — which changes
   * nothing, gives no feedback, and reads as the add having failed.
   *
   * Keyed by provider as well as id because `remoteId` is not an identity.
   * SoundCloud ids are plain integers and the database's own uniqueness is on
   * `(source, remote_id)`; a bare-id set would let one provider's result mark
   * another's.
   */
  filed = new SvelteSet<string>();

  /** The key `filed` is indexed by. */
  #key(provider: Provider, remoteId: string) {
    return `${provider}:${remoteId}`;
  }

  /** Whether the library already holds this result. */
  isFiled(result: SearchResult) {
    return this.filed.has(this.#key(result.provider, result.remoteId));
  }

  /**
   * Re-asks about whatever is currently on screen.
   *
   * For coming back to a search that was left open: the results are still the
   * ones the provider returned, but the library may have changed underneath
   * them in the meantime.
   */
  async refreshFiled() {
    await this.#markFiled([
      ...(this.answer?.tracks ?? []),
      ...(this.opened?.tracks ?? []),
      ...(this.artistPage?.tracks ?? []),
    ]);
  }

  /**
   * The track a result became when it was saved this session, by
   * `provider:remoteId`: what lets a result row show that it is the one
   * playing.
   */
  #trackIds = new SvelteMap<string, number>();

  /** The result's track id, when it was saved this session. */
  trackIdOf(result: SearchResult) {
    return this.#trackIds.get(this.#key(result.provider, result.remoteId)) ?? null;
  }

  #saved(result: SearchResult, trackId: number) {
    this.#trackIds.set(this.#key(result.provider, result.remoteId), trackId);
  }

  /**
   * Asks the database which of these it already holds, and marks them.
   *
   * Best effort and silent. A failure here leaves rows offering to add
   * something already added, which is where this started — annoying, not
   * broken — and is not worth a toast over a list the user is reading.
   *
   * The answer replaces what was known about these exact ids, in both
   * directions -- so a track removed from the library elsewhere loses its
   * badge the next time it is searched for, rather than claiming forever that
   * it is still filed. Ids this was not asked about are left alone, which is
   * what keeps two searches in flight from undoing each other.
   */
  async #markFiled(results: SearchResult[]) {
    if (results.length === 0) return;

    // One call per provider. In practice a result list is all one provider,
    // but an opened artist page reached from a track is not guaranteed to be,
    // and the backend scopes the question by provider anyway.
    const byProvider = new Map<Provider, string[]>();
    for (const result of results) {
      const ids = byProvider.get(result.provider);
      if (ids) ids.push(result.remoteId);
      else byProvider.set(result.provider, [result.remoteId]);
    }

    await Promise.all(
      [...byProvider].map(async ([provider, remoteIds]) => {
        try {
          const found = new Set(
            await library.filedRemoteIds(provider, remoteIds),
          );
          for (const id of remoteIds) {
            const key = this.#key(provider, id);
            if (found.has(id)) this.filed.add(key);
            else this.filed.delete(key);
          }
        } catch {
          // Deliberately silent -- see above.
        }
      }),
    );
  }

  /**
   * Saves a result as a `saved` track and plays it.
   *
   * Saving is idempotent per provider, so picking the same result twice reuses
   * the existing track rather than duplicating it — which also means play
   * counts and any edited title survive.
   */
  /**
   * Plays a track, and everything around it when there is a surrounding.
   *
   * Pressing play on the fourth song of a playlist means "play this playlist,
   * from here" — not "play this one song and then stop". The context is what
   * makes the rest follow, and what gives shuffle and repeat something to act
   * on; without it the queue ends after one track and the other forty-nine
   * might as well not have been opened.
   *
   * Nothing about this needs the playlist to be in the library. The tracks
   * become ordinary rows on the way to the queue, exactly as a single
   * audition does, and stay out of the library just the same.
   */
  async playFromHere(result: SearchResult) {
    const opened = this.opened;
    if (!opened) return this.playResult(result);

    const index = opened.tracks.findIndex(
      (track) => track.remoteUrl === result.remoteUrl,
    );
    if (index < 0) return this.playResult(result);

    this.saving = result.remoteId;
    try {
      await this.playAll(index);
    } finally {
      this.saving = null;
    }
  }

  async playResult(result: SearchResult) {
    this.saving = result.remoteId;

    try {
      const trackId = await providers.saveRemoteTrack(result);
      this.#saved(result, trackId);
      // Deliberately *not* added to the library. Playing something to find out
      // whether you like it is not a decision to keep it, and nine rejected
      // auditions in the library is the cost of assuming otherwise. History
      // remembers it either way, which is the way back if it turns out to be
      // the one.
      //
      // Resolving the stream takes seconds; the player reports `loading`
      // until audio actually starts.
      await playFromSearch([trackId], 0, `${this.providerName} search`);
    } catch (e) {
      toast.error(String(e));
    } finally {
      this.saving = null;
    }
  }

  /**
   * Saves a result as a track without playing it, returning its id.
   *
   * This is what makes "queue a search result" and "add one to a playlist"
   * work: the result becomes an ordinary track first, and from then on nothing
   * downstream can tell it apart from a local one.
   */
  async saveResult(result: SearchResult): Promise<number | null> {
    this.saving = result.remoteId;
    try {
      const trackId = await providers.saveRemoteTrack(result);
      this.#saved(result, trackId);
      await trackStore.load();
      return trackId;
    } catch (e) {
      toast.error(String(e));
      return null;
    } finally {
      this.saving = null;
    }
  }

  /**
   * Saves a result and files it in the library.
   *
   * The explicit gesture that nothing else performs: every other path here
   * creates the row without claiming the user wants to keep it.
   */
  async addToLibrary(result: SearchResult): Promise<boolean> {
    this.saving = result.remoteId;
    try {
      const trackId = await providers.saveRemoteTrack(result);
      this.#saved(result, trackId);
      await library.setInLibrary(trackId, true);
      this.filed.add(this.#key(result.provider, result.remoteId));
      await Promise.all([trackStore.load(), libraryView.refresh()]);
      return true;
    } catch (e) {
      toast.error(String(e));
      return false;
    } finally {
      this.saving = null;
    }
  }

  /** Runs immediately — for the Enter key, a switch, a recent search or Retry. */
  async searchNow() {
    clearTimeout(this.#debounce);
    this.pending = false;
    if (this.query.trim() === "") return;
    await this.search(this.query);
  }

  /** Again, after an error: the search, or the playlist or artist that failed to open. */
  retry() {
    const again = this.#retry;
    this.#retry = null;
    this.error = null;
    (again ?? (() => void this.searchNow()))();
  }

  /** A recent search, run again on the source and kind now chosen. */
  async useRecent(query: string) {
    this.query = query;
    this.#closeAll();
    await this.searchNow();
  }

  removeRecent(query: string) {
    this.recents = this.recents.filter((q) => q !== query);
    void writeSetting("searchRecents", $state.snapshot(this.recents));
  }

  /**
   * Records a search that ran, newest first, once each.
   *
   * A query that only extends the newest one replaces it: a pause past the
   * debounce while typing "juniper" runs "juni" too, and that half word is
   * not a search anyone made.
   */
  #remember(query: string) {
    const q = query.trim();
    if (q === "") return;
    const lower = q.toLowerCase();
    const rest = this.recents.filter((r) => r.toLowerCase() !== lower);
    if (rest.length > 0 && lower.startsWith(rest[0].toLowerCase())) rest.shift();
    this.recents = [q, ...rest].slice(0, RECENTS);
    void writeSetting("searchRecents", $state.snapshot(this.recents));
  }

  /** Puts an answer on screen, records its query, and asks which of its songs are filed. */
  #show(answer: Answer) {
    this.answer = answer;
    this.#remember(answer.query);
    // Not awaited: the rows are already on screen and readable, and the
    // badge is an annotation on them rather than something to wait for.
    void this.#markFiled(answer.tracks);
  }

  /**
   * One request: the current source and kind, for this query (refresh S40a).
   * An answer already in the cache is shown at once, with no request.
   */
  async search(query: string) {
    const { source, kind, provider } = this;
    const request = ++this.#latestRequest;
    this.error = null;

    const key = cacheKey(source, kind, query);
    const cached = this.#cache.get(key);
    if (cached) {
      this.searching = false;
      this.#show({ ...cached, query });
      return;
    }

    this.searching = true;

    try {
      let answer: Answer;
      if (kind === "track") {
        // The music catalogue has its own command, which falls back to yt-dlp
        // by itself if the endpoint is unavailable — so a failure here is a
        // real failure rather than the private API having moved again.
        const tracks =
          source === "ytmusic"
            ? await providers.searchYtMusic(query, 25)
            : await providers.searchProvider(provider, query, 25);
        answer = { source, kind, query, tracks, collections: [] };
      } else {
        const collections = await playlists.searchCollections(provider, kind, query);
        answer = { source, kind, query, tracks: [], collections };
      }

      if (request !== this.#latestRequest) return;

      this.#cache.delete(key);
      this.#cache.set(key, answer);
      if (this.#cache.size > CACHE_LIMIT) {
        this.#cache.delete(this.#cache.keys().next().value!);
      }
      this.#show(answer);
    } catch (e) {
      if (request !== this.#latestRequest) return;
      this.error = `Couldn't search ${this.providerName}: ${e}`;
      this.#retry = null;
      this.answer = null;
    } finally {
      // Only the newest request owns the spinner, or a superseded one would
      // switch it off while a newer search is still running.
      if (request === this.#latestRequest) this.searching = false;
    }
  }

  // --- playlists and artists ------------------------------------------

  /**
   * What the search is looking for.
   *
   * Not every provider can answer every question, and which ones it can comes
   * from the backend rather than from a list kept here — see
   * `Provider::searchable_kinds`. YouTube and SoundCloud answer all three;
   * YT Music answers songs only (`sources`), so its other chips stay on
   * screen, disabled.
   *
   * Not remembered: a visit after a restart opens on Songs.
   */
  kind = $state<SearchKind>("track");

  /** The playlist or artist being looked inside, if any. */
  opened = $state<OpenedCollection | null>(null);
  /** The track whose artists are being chosen between, if any. */
  artistChoice = $state<ArtistChoice | null>(null);
  /**
   * Which credit lookup is the current one.
   *
   * A number rather than the choice object it belongs to. `$state` hands back
   * a *proxy* of whatever is assigned to it, so `this.artistChoice !== choice`
   * compares a proxy against the raw object and is true on every path,
   * including the successful one -- which left the dialog saying "Asking
   * YouTube who is on this track…" forever. Proven rather than guessed: a
   * compiled rune module returns `store.value === original` as `false`.
   */
  #artistRequest = 0;
  expanding = $state(false);
  importing = $state(false);

  get kinds(): SearchKind[] {
    return this.sources.find((s) => s.id === this.source)?.kinds ?? ["track"];
  }

  /**
   * Switches kind and re-runs the query. The old kind's answer stays,
   * dimmed, under its own meta ("25 songs on YT Music") until the new one
   * replaces it, rather than an empty page for the seconds a search takes.
   */
  async setKind(kind: SearchKind) {
    if (kind === this.kind || !this.kinds.includes(kind)) return;

    this.kind = kind;
    this.error = null;
    this.#closeAll();

    await this.searchNow();
  }

  /**
   * Looks inside a playlist or artist.
   *
   * The search results behind it are kept exactly as they are: going back has
   * to be instant, and re-running the search to rebuild a list the user was
   * just looking at would cost seconds to arrive at the same thing.
   */
  async openCollection(collection: Collection) {
    // An artist is a page of tabs of its own (odd/tasks/artist-page.md S5).
    if (collection.kind === "artist") return this.openArtist(collection);

    this.#closeArtist();
    this.expanding = true;
    this.error = null;
    this.opened = { collection, tracks: [] };

    try {
      const expansion = await playlists.expandCollection(collection.provider, collection.kind, collection.url);

      // Still the one being opened? A second click while the first was in
      // flight would otherwise fill this one with the other's tracks.
      if (this.opened?.collection.url !== collection.url) return;

      // The page's own description of itself replaces the row that led here.
      // That row is whatever a search happened to say — and for an artist
      // reached from a track it is a bare name with no picture at all.
      //
      // Field by field rather than wholesale: a provider that omits something
      // should leave what the search already knew, not blank it. A search
      // result carrying artwork the page does not is common, and losing it
      // would be a visible regression from the row the user just clicked.
      this.opened = {
        collection: {
          ...expansion.collection,
          title: expansion.collection.title || collection.title,
          uploader: expansion.collection.uploader ?? collection.uploader,
          itemCount: expansion.collection.itemCount ?? collection.itemCount,
          followerCount:
            expansion.collection.followerCount ?? collection.followerCount,
          thumbnailUrl:
            expansion.collection.thumbnailUrl ?? collection.thumbnailUrl,
        },
        tracks: expansion.tracks,
      };

      void this.#markFiled(expansion.tracks);
    } catch (e) {
      if (this.opened?.collection.url !== collection.url) return;
      this.error = `Couldn't open “${collection.title}”: ${e}`;
      // Retry under the field opens it again, not the search.
      this.#retry = () => void this.openCollection(collection);
      this.opened = null;
    } finally {
      this.expanding = false;
    }
  }

  /**
   * Follows a track's byline, asking first when it covers more than one person.
   *
   * Three cases, and the row itself says which:
   *
   * - The credits are already in hand (YouTube Music names and links each
   *   artist) — the choice opens instantly.
   * - The row is a collaboration, so the credits exist but were never sent: a
   *   plain YouTube search reports "benny blanco and 2 more" and no channel at
   *   all. They cost a full extraction, ~4s, which is why it is paid here on a
   *   click rather than for all twenty-five rows of every search.
   * - Anything else is one artist, and a dialog offering the only option would
   *   be a click for nothing.
   */
  async chooseArtistOf(result: SearchResult) {
    if (result.artists.length > 1) {
      this.artistChoice = {
        title: result.title,
        artists: result.artists,
        loading: false,
        error: null,
      };
      return;
    }

    if (!result.collaboration) {
      await this.openArtistOf(result);
      return;
    }

    await this.#askWhoIsOn(result.remoteUrl, result.title, this.provider);
  }

  /**
   * Asks the provider who is on a track, and shows the answer.
   *
   * The dialog is opened *before* the question is asked, because the answer
   * takes a full extraction — measured at 4.2s for an ordinary video and up to
   * 6.5s for a collaboration — and a click with nothing on screen for six
   * seconds reads as a click that did not register.
   *
   * One artist means there was never a choice to make, so it opens their page
   * instead of showing a list of one. That is the ordinary outcome for a track
   * saved before the channel URL was stored, and the lookup has just taught the
   * row its page, so it is the last time that track pays for this.
   */
  async #askWhoIsOn(trackUrl: string, title: string, provider: Provider) {
    const request = ++this.#artistRequest;

    this.artistChoice = { title, artists: [], loading: true, error: null };

    try {
      const artists = await providers.trackArtists(trackUrl);

      // Still the one being asked about? Opening another row's credits while
      // this was in flight would otherwise fill this dialog with the other's
      // people. Compared by request number rather than by object identity:
      // `$state` stores a proxy, so `this.artistChoice !== choice` is true
      // even for the object that was just assigned — which is what made this
      // dialog load forever.
      if (request !== this.#artistRequest) return;

      // One artist was never a choice, so there is nothing to ask.
      if (artists.length === 1) {
        await this.goToArtist(artists[0], provider);
        return;
      }
      this.artistChoice = { title, artists, loading: false, error: null };
    } catch (e) {
      if (request !== this.#artistRequest) return;
      this.artistChoice = { title, artists: [], loading: false, error: String(e) };
    }
  }

  closeArtistChoice() {
    // Bumped so a lookup still in flight cannot reopen a dialog the user has
    // just dismissed.
    this.#artistRequest++;
    this.artistChoice = null;
  }

  /**
   * Follows the artist of a track in the library, the player bar or a queue.
   *
   * A library row is not a search result: it has no channel URL attached to
   * it, only whatever the database recorded. So the route is decided by what
   * the row actually knows, worst case last:
   *
   * - a stored channel page — opened directly, and instant
   * - a YouTube track with no stored page — asked, which is exact and teaches
   *   the row its page for next time
   * - anything else with a name — searched for, which is a lead rather than an
   *   answer but costs nothing
   * - a local file — nothing to open, and saying so beats a dead click
   */
  async openArtistOfTrack(trackId: number) {
    let link: ArtistLink;
    try {
      link = await library.artistLink(trackId);
    } catch (e) {
      toast.error(String(e));
      return;
    }

    // A local file has no page of its own anywhere. Its artist may still be
    // out there though, so the name is worth searching for rather than
    // refusing — "there is no page" is true of the file, not of the artist.
    if (!link.provider) {
      if (link.name) {
        await this.searchArtists(link.name);
        return;
      }
      toast("Nothing on this track says who made it.");
      return;
    }
    // The core sends the track's `source` column as a plain string, and a
    // track with an artist link only ever comes from a provider. Typing the
    // field as `Provider` in Rust would make this narrowing unnecessary.
    const provider = link.provider as Provider;

    nav.go("search");

    // Asked before anything is opened, and before `url` is consulted. A row
    // stores one channel page, and for a song by three people that page is
    // whichever of them the provider listed first — so going there is not a
    // shortcut, it is quietly answering a question that has three answers.
    if (link.artists.length > 1) {
      this.artistChoice = {
        title: link.name ?? "this track",
        artists: link.artists,
        loading: false,
        error: null,
      };
      return;
    }

    if (link.url) {
      await this.openCollection({
        provider,
        kind: "artist",
        url: link.url,
        title: link.name ?? "Artist",
        uploader: null,
        itemCount: null,
        followerCount: null,
        thumbnailUrl: null,
      });
      return;
    }

    // Only YouTube can be asked. SoundCloud reports its uploader on every
    // result it returns, so a row missing one is simply older than the column
    // — and its name is a reliable thing to search for, because SoundCloud
    // has no co-owned uploads to turn a name into a byline.
    if (link.provider === "youtube" && link.trackUrl) {
      await this.#askWhoIsOn(link.trackUrl, link.name ?? "this track", "youtube");
      return;
    }

    if (link.name) {
      await this.searchArtists(link.name, provider);
      return;
    }

    toast("Nothing was recorded about who made this track.");
  }

  /**
   * Opens one chosen artist.
   *
   * A guest on a plain YouTube result has no page reported for them, so this
   * searches for the name instead of guessing at a URL. That is also the more
   * honest answer: several channels can carry the same artist's name, and
   * which one is theirs is a judgement the user can make and this cannot.
   */
  async goToArtist(artist: Artist, provider: Provider = this.provider) {
    this.artistChoice = null;

    if (artist.url) {
      nav.go("search");
      await this.openCollection({
        provider,
        kind: "artist",
        url: artist.url,
        title: artist.name,
        uploader: null,
        itemCount: null,
        followerCount: null,
        // Unknown from a credit line — the artist page fills them in from the
        // page itself the moment it opens.
        thumbnailUrl: null,
      });
      return;
    }

    await this.searchArtists(artist.name, provider);
  }

  /** Runs an artist search for a name, whatever tab the user was on. */
  async searchArtists(name: string, provider: Provider = this.provider) {
    clearTimeout(this.#debounce);
    nav.go("search");
    this.#closeAll();

    // The tab has to reach the right service, or the search runs against the
    // wrong one: following a SoundCloud track's artist from the library while
    // the Search view happens to be on YouTube would look up the name there.
    if (this.provider !== provider) this.source = provider;

    // The YT Music tab searches tracks and nothing else, so leaving it
    // selected would put the tab bar on a tab it does not have and run a
    // search it cannot answer. Falling back to the service the tab reaches --
    // ytmusic is YouTube -- keeps the UI and the request in step.
    if (!this.kinds.includes("artist")) this.source = this.provider;

    this.kind = "artist";
    this.query = name;
    this.pending = false;
    this.error = null;

    await this.search(name);
  }

  /** Opens the artist behind a track, without needing artist search. */
  async openArtistOf(result: SearchResult) {
    if (!result.channelUrl) return;

    await this.openCollection({
      provider: result.provider,
      kind: "artist",
      url: result.channelUrl,
      title: result.channel ?? "Artist",
      uploader: null,
      itemCount: null,
      followerCount: null,
      // All unknown from a track row — the artist page fills them in from
      // the page itself the moment it opens.
      thumbnailUrl: null,
    });
  }

  /**
   * One step out: a release back to the artist page it was opened from, an
   * artist reached from another's page back to that one, anything else back
   * to the results.
   */
  back() {
    this.error = null;
    this.#openRequest++;
    const page = this.artistPage;
    if (page && this.opened && !this.artistView) {
      this.expanding = false;
      this.opened = { collection: page.collection, tracks: [] };
      return;
    }
    const previous = this.#artistTrail.at(-1);
    if (page && previous) {
      this.#artistTrail = this.#artistTrail.slice(0, -1);
      this.artistPage = previous;
      this.opened = { collection: previous.collection, tracks: [] };
      return;
    }
    this.#closeAll();
  }

  // --- the artist page ------------------------------------------------

  /**
   * The online artist page on screen, or under the release opened from it.
   *
   * `opened` holds the artist's own collection (and no tracks) while the page
   * shows, so everything that steps out of an opened page -- Back in the
   * title bar, Alt+Left, the mouse's back button -- steps out of this one
   * too, one level at a time (`back`).
   */
  artistPage = $state.raw<ArtistPage | null>(null);
  /** The artist pages an artist was opened from (Fans also like, Go to artist), for Back. */
  #artistTrail = $state.raw<ArtistPage[]>([]);
  /** Which release opening is the current one; Back or another opening supersedes it. */
  #openRequest = 0;

  /** The artist page Back returns to from this one, by name, when it came from another's. */
  get artistBackTo(): string | null {
    return this.#artistTrail.at(-1)?.header.title ?? null;
  }

  /** The artist page itself is on screen, not a release opened from it. */
  get artistView() {
    return this.artistPage !== null && this.opened?.collection.kind === "artist";
  }

  #closeArtist() {
    this.artistPage = null;
    this.#artistTrail = [];
  }

  #closeAll() {
    this.#openRequest++;
    this.opened = null;
    this.#closeArtist();
  }

  /** Opens an artist's page, the one on screen kept for Back when this one comes from it. */
  async openArtist(collection: Collection) {
    const current = this.artistPage;
    if (current && this.artistView && current.collection.url === collection.url) {
      current.select("overview");
      return;
    }
    this.#openRequest++;
    this.error = null;
    this.expanding = false;
    if (current) this.#artistTrail = [...this.#artistTrail, current].slice(-10);
    const page = new ArtistPage(collection, (tracks) => void this.#markFiled(tracks));
    this.artistPage = page;
    this.opened = { collection, tracks: [] };
    await page.open();
  }

  /**
   * Opens a release or playlist card of the artist page as the opened
   * collection page; Back returns to the artist, on the same tab.
   */
  async openRelease(release: ReleaseRef) {
    const page = this.artistPage;
    const source = page?.source;
    if (!page || !source) return;

    const request = ++this.#openRequest;
    const known = page.releaseById(release.id);
    const kind = release.kind ?? known?.kind ?? "album";
    const placeholder: Collection = {
      provider: page.collection.provider,
      kind: "playlist",
      url: release.url ?? known?.url ?? release.id,
      title: release.title,
      uploader: page.header.title,
      itemCount: release.trackCount ?? known?.trackCount ?? null,
      followerCount: null,
      thumbnailUrl: release.thumbnailUrl ?? known?.thumbnailUrl ?? null,
    };
    const look = {
      source,
      kindLine: `${releaseKindLabel(kind)} on ${catalogName(source)}`,
      backTo: page.header.title,
    };

    page.returnFocus = release.id;
    this.error = null;
    this.expanding = true;
    this.opened = { collection: placeholder, tracks: [], ...look };

    try {
      const expansion = await artistApi.openRelease(source, release.id);
      if (request !== this.#openRequest) return;
      const c = expansion.collection;
      this.opened = {
        collection: {
          ...c,
          // Never an artist: that would put the artist page back on screen.
          kind: "playlist",
          title: c.title || placeholder.title,
          uploader: c.uploader ?? placeholder.uploader,
          itemCount: c.itemCount ?? placeholder.itemCount,
          thumbnailUrl: c.thumbnailUrl ?? placeholder.thumbnailUrl,
        },
        tracks: expansion.tracks,
        ...look,
      };
      void this.#markFiled(expansion.tracks);
    } catch (e) {
      if (request !== this.#openRequest) return;
      toast.error(`Couldn't open “${release.title}”: ${e}`);
      this.opened = { collection: page.collection, tracks: [] };
    } finally {
      if (request === this.#openRequest) this.expanding = false;
    }
  }

  /** Plays a release from its card without opening it: read in the background, then played from the top. */
  async playRelease(release: ReleaseRef) {
    const source = this.artistPage?.source;
    if (!source) return;
    this.importing = true;
    try {
      const expansion = await artistApi.openRelease(source, release.id);
      await this.#playTracks(expansion.tracks, 0, expansion.collection.title || release.title);
    } catch (e) {
      toast.error(String(e));
    } finally {
      this.importing = false;
    }
  }

  /**
   * Plays a list from one of its rows: the list exactly as the page shows it
   * (sorted, filtered), so what follows is what the user sees under it.
   */
  async playFrom(tracks: SearchResult[], result: SearchResult, contextName: string) {
    const index = tracks.findIndex((t) => t.remoteUrl === result.remoteUrl);
    if (index < 0) return this.playResult(result);
    this.saving = result.remoteId;
    try {
      await this.playList(tracks, index, contextName);
    } finally {
      this.saving = null;
    }
  }

  /** Plays a list from `startIndex`, its tracks saved in one go first (as `playAll`). */
  async playList(tracks: SearchResult[], startIndex: number, contextName: string) {
    if (tracks.length === 0) return;
    this.importing = true;
    try {
      await this.#playTracks(tracks, startIndex, contextName);
    } catch (e) {
      toast.error(String(e));
    } finally {
      this.importing = false;
    }
  }

  /** The list shuffled, from a random track (as `shuffleAll`). */
  async shuffleList(tracks: SearchResult[], contextName: string) {
    if (tracks.length === 0) return;
    if (!player.shuffle) await player.toggleShuffle();
    await this.playList(tracks, Math.floor(Math.random() * tracks.length), contextName);
  }

  async #playTracks(tracks: SearchResult[], startIndex: number, contextName: string) {
    const ids = await providers.saveRemoteTracks(tracks);
    tracks.forEach((track, i) => this.#saved(track, ids[i]));
    await playFromSearch(ids, startIndex, contextName);
  }

  /**
   * Plays everything in the open collection, in order.
   *
   * One bulk save, then one queue — the tracks become ordinary rows first, and
   * from that point the player cannot tell this from a local playlist. Shuffle
   * and repeat therefore work on it without knowing it is remote, because they
   * act on the context and the context is just track ids.
   */
  async playAll(startIndex = 0) {
    const opened = this.opened;
    if (!opened || opened.tracks.length === 0) return;

    this.importing = true;
    try {
      await this.#playTracks(opened.tracks, startIndex, opened.collection.title);
    } catch (e) {
      toast.error(String(e));
    } finally {
      this.importing = false;
    }
  }

  /**
   * Plays the collection shuffled.
   *
   * Shuffle is turned on *before* the queue exists, because the coordinator
   * re-derives the permutation over whatever a new context contains and keeps
   * the starting track at the front. Doing it afterwards would leave the first
   * track being the list's head, which is not what the button says.
   *
   * The start is picked at random for the same reason: "shuffle" that always
   * opens with track one is not shuffled in the only place the user can see.
   */
  async shuffleAll() {
    const opened = this.opened;
    if (!opened || opened.tracks.length === 0) return;

    if (!player.shuffle) await player.toggleShuffle();
    await this.playAll(Math.floor(Math.random() * opened.tracks.length));
  }

  /**
   * Copies the open collection into a playlist of the user's own.
   *
   * The tracks are saved but deliberately not filed in the library: importing
   * a fifty-track album says "keep this list", not "put fifty tracks in my
   * library". Each one can still be added individually from inside it.
   */
  async importCollection(): Promise<number | null> {
    const opened = this.opened;
    if (!opened || opened.tracks.length === 0) return null;
    return this.importTracks(opened.collection, opened.tracks);
  }

  /**
   * Keeps a list as a playlist of the user's own, under the collection's
   * name and address (`savedAs` finds it by that address). The artist page
   * keeps its songs this way, in the order on screen.
   */
  async importTracks(collection: Collection, tracks: SearchResult[]): Promise<number | null> {
    if (tracks.length === 0) return null;

    this.importing = true;
    try {
      const trackIds = await providers.saveRemoteTracks(tracks);
      tracks.forEach((track, i) => this.#saved(track, trackIds[i]));

      const playlist = await playlists.importPlaylist(collection.title, collection.provider, collection.url, trackIds);

      await playlistStore.load();
      toast.success(
        `Saved “${playlist.name}” — ${trackIds.length} tracks, in your playlists.`,
      );
      return playlist.id;
    } catch (e) {
      toast.error(String(e));
      return null;
    } finally {
      this.importing = false;
    }
  }
}

export const providerSearch = new ProviderSearchStore();
