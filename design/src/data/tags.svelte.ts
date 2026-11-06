/**
 * Fake tags for the lab's library (S29), after the app's `src/lib/tags.svelte.ts`
 * and `src/lib/tag-colors.ts`: a tag has an id, a name and an optional palette
 * colour; an unset colour takes one from its id, so the first ten tags differ.
 *
 * Which songs carry which tag is a fixed function of the song and tag ids, so
 * every reload shows the same library. Renaming, recolouring, creating and
 * deleting are real for the visit (not saved); deleting keeps the tag aside so
 * Undo brings it back with its songs.
 */

import { allTracks } from "./tracks";

/** The app's palette (`TAG_COLORS` in `tags.rs`), name → oklch hue. */
export const TAG_HUES: Record<string, number> = {
	rose: 12,
	orange: 55,
	amber: 85,
	lime: 130,
	emerald: 165,
	teal: 195,
	sky: 235,
	indigo: 270,
	violet: 300,
	fuchsia: 330,
};

export const PALETTE = Object.keys(TAG_HUES);

/** `tagHue` from the app: the chosen colour, else one from the id. */
export function tagHue(tagId: number, color: string | null | undefined): number {
	if (color && color in TAG_HUES) return TAG_HUES[color];
	return TAG_HUES[PALETTE[Math.abs(tagId) % PALETTE.length]];
}

export type Tag = { id: number; name: string; color: string | null };

/** Seeded tags with the share of songs (in %) that carry each. */
const SEED: (Tag & { share: number })[] = [
	{ id: 1, name: "chill", color: null, share: 22 },
	{ id: 2, name: "workout", color: "orange", share: 12 },
	{ id: 3, name: "late night", color: "indigo", share: 15 },
	{ id: 4, name: "favourites", color: "rose", share: 8 },
	{ id: 5, name: "live", color: null, share: 6 },
	{ id: 6, name: "acoustic", color: "emerald", share: 10 },
	{ id: 7, name: "instrumental", color: null, share: 9 },
	{ id: 8, name: "rainy day", color: "sky", share: 7 },
	{ id: 9, name: "road trip", color: "amber", share: 11 },
	{ id: 10, name: "to sort", color: null, share: 0 },
];

/** A stable 0..99 per (song, tag). */
function roll(trackId: number, tagId: number): number {
	let h = Math.imul(trackId + 1, 0x9e3779b1) ^ Math.imul(tagId, 0x85ebca6b);
	h ^= h >>> 15;
	h = Math.imul(h, 0xc2b2ae35);
	h ^= h >>> 13;
	return (h >>> 0) % 100;
}

/** Seeded assignments, by song id, in seed order. Never changes. */
const ASSIGNED = new Map<number, number[]>();
/** Seeded song count per tag id. */
const COUNTS = new Map<number, number>();
for (const track of allTracks) {
	const ids = SEED.filter((tag) => roll(track.id, tag.id) < tag.share).map((tag) => tag.id);
	if (ids.length === 0) continue;
	ASSIGNED.set(track.id, ids);
	for (const id of ids) COUNTS.set(id, (COUNTS.get(id) ?? 0) + 1);
}

class TagStore {
	tags = $state<Tag[]>(SEED.map(({ id, name, color }) => ({ id, name, color })));
	/** The last deleted tag and where it stood, for Undo. */
	lastDeleted = $state<{ tag: Tag; index: number } | null>(null);
	#nextId = SEED.length + 1;

	/** Ids that still exist, for filters and rows to drop deleted ones. */
	readonly ids = $derived(new Set(this.tags.map((t) => t.id)));

	/** Songs in the whole library carrying no existing tag. */
	readonly untaggedCount = $derived.by(() => {
		let n = 0;
		for (const track of allTracks) if (this.idsFor(track.id).length === 0) n += 1;
		return n;
	});

	byId(id: number): Tag | undefined {
		return this.tags.find((t) => t.id === id);
	}

	/** A song's existing tag ids, in seed order. */
	idsFor(trackId: number): number[] {
		return (ASSIGNED.get(trackId) ?? []).filter((id) => this.ids.has(id));
	}

	/** A song's tags, in the list's order. */
	forTrack(trackId: number): Tag[] {
		const ids = this.idsFor(trackId);
		return this.tags.filter((t) => ids.includes(t.id));
	}

	/** Songs carrying this tag in the whole library (new tags carry none). */
	count(id: number): number {
		return COUNTS.get(id) ?? 0;
	}

	/** Case- and space-insensitive, as the app matches names. */
	find(name: string): Tag | undefined {
		const key = name.trim().toLowerCase();
		return this.tags.find((t) => t.name.toLowerCase() === key);
	}

	/** Creates a tag, or returns the one already named so. */
	create(name: string): Tag | null {
		const trimmed = name.trim();
		if (trimmed === "") return null;
		const existing = this.find(trimmed);
		if (existing) return existing;
		const tag: Tag = { id: this.#nextId++, name: trimmed, color: null };
		this.tags.push(tag);
		this.lastDeleted = null;
		return tag;
	}

	/** Refuses an empty name or one another tag already has. */
	rename(id: number, name: string): boolean {
		const trimmed = name.trim();
		const tag = this.byId(id);
		if (!tag || trimmed === "") return false;
		const clash = this.find(trimmed);
		if (clash && clash.id !== id) return false;
		tag.name = trimmed;
		return true;
	}

	setColor(id: number, color: string | null) {
		const tag = this.byId(id);
		if (tag) tag.color = color;
	}

	destroy(id: number) {
		const index = this.tags.findIndex((t) => t.id === id);
		if (index < 0) return;
		const [tag] = this.tags.splice(index, 1);
		this.lastDeleted = { tag: { ...tag }, index };
	}

	undoDelete() {
		const last = this.lastDeleted;
		if (!last) return;
		this.tags.splice(Math.min(last.index, this.tags.length), 0, last.tag);
		this.lastDeleted = null;
	}
}

export const tagStore = new TagStore();
