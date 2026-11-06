import { PROVIDER_NAMES, sourceInfo, type Collection, type Provider, type Song } from "../../../data/catalogue";
import { player } from "../../../data/player.svelte";
import { playlists } from "../../../data/playlists";
import { playlistNotice } from "../playlist/notice.svelte";
import { searchState } from "./search.svelte";

/**
 * What the Search page's rows and pages do (S40f, g), in one place so a
 * result row and a song inside an opened playlist offer the same actions
 * (the app's `resultRow` snippet is shared for the same reason).
 *
 * The lab's player holds library songs only (`data/player.svelte.ts`), so a
 * streamed result says what the app would do, as the history does
 * (`panel/QueueTab.svelte`); a result that is a library song plays it.
 * Nothing here claims that playing saves to the library (S40j): in the app
 * it does not (`playResult`), and "+" is the only way in.
 */

/** "The app would stream …": the history's notice for a streamed song. */
export function streamNotice(title: string, provider: Provider | "YouTube" | "SoundCloud") {
	const name = provider === "youtube" || provider === "soundcloud" ? PROVIDER_NAMES[provider] : provider;
	// Shorter than the history's line: the strip holds one line of 520px.
	playlistNotice.show({ message: `The app would stream “${title}” from ${name} (lab: library songs only)` });
}

/** Play: the library song when the result is one, else the notice. */
export function playSong(song: Song) {
	if (song.libraryId !== null) {
		if (player.isCurrent(song.libraryId)) player.togglePlayPause();
		else player.playQueue([song.libraryId], 0, `${sourceInfo(song.source).name} search`);
		return;
	}
	streamNotice(song.title, song.provider);
}

/** A collection's Play and Shuffle: streamed songs, so the notice (the app saves and queues them all, `playAll`). */
export function playCollection(collection: Collection, shuffled: boolean) {
	playlistNotice.show({
		message: `The app would ${shuffled ? "shuffle" : "play"} “${collection.name}” from ${PROVIDER_NAMES[collection.provider]} (lab: library songs only)`,
	});
}

export function inLibrary(song: Song): boolean {
	return song.libraryId !== null || searchState.added.has(song.id);
}

/** "+": the explicit gesture (S40f); lab state only, with Undo. */
export function addToLibrary(song: Song) {
	if (inLibrary(song)) return;
	searchState.added.add(song.id);
	playlistNotice.show({
		message: `Added “${song.title}” to your library`,
		action: { label: "Undo", run: () => searchState.added.delete(song.id) },
	});
}

/** A playlist or artist page's Save to library: kept as a playlist of your own in the app (`importCollection`). */
export function toggleSaved(collection: Collection) {
	if (searchState.saved.has(collection.id)) {
		searchState.saved.delete(collection.id);
		playlistNotice.show({ message: `Removed “${collection.name}” from your library` });
		return;
	}
	searchState.saved.add(collection.id);
	playlistNotice.show({
		message: `Saved “${collection.name}” to your library as a playlist`,
		action: { label: "Undo", run: () => searchState.saved.delete(collection.id) },
	});
}

export function openOn(provider: Provider) {
	playlistNotice.show({ message: `The app would open this on ${PROVIDER_NAMES[provider]} in your browser` });
}

/** Playlists of your own a song's ⋯ offers (the seeded ones, first four). */
const TARGETS = playlists.slice(0, 4);

/** A song's ⋯ (S40f): Add to playlist, Go to artist, Open on <service>. */
export function songMenu(song: Song, goToArtist: (song: Song) => void) {
	return [
		{
			kind: "action" as const,
			label: "Add to playlist",
			options: TARGETS.map((p) => ({ value: String(p.id), label: `Add to ${p.name}` })),
			onselect: (value: string) => {
				const target = TARGETS.find((p) => String(p.id) === value);
				if (target) playlistNotice.show({ message: `Added “${song.title}” to “${target.name}” (lab: the playlist does not change)` });
			},
		},
		{
			kind: "action" as const,
			label: "Song",
			options: [
				{ value: "artist", label: `Go to ${song.artist}` },
				{ value: "open", label: `Open on ${PROVIDER_NAMES[song.provider]}` },
			],
			onselect: (value: string) => {
				if (value === "artist") goToArtist(song);
				else openOn(song.provider);
			},
		},
	];
}
