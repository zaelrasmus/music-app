/**
 * A list's tag filter (S29d), shared by the library and the playlist page
 * (S35b): included and excluded tags, Untagged, and how included tags
 * combine. The Tags popover and the active filters strip take one of these,
 * so each page filters on its own: a playlist's tags never narrow the
 * library, and leaving the page leaves its filter behind.
 *
 * `LibraryState` extends it (its tags come from the URL for screenshots);
 * a playlist page holds a fresh one for the visit.
 */

import { tagStore } from "../../../data/tags.svelte";

/** Any: one of the included tags. All: every one. Exact: every one and no other tag. */
export type TagMatch = "any" | "all" | "exact";

export const MATCHES: readonly TagMatch[] = ["any", "all", "exact"];

export class TagFilter {
	/** Tag ids the list must carry (combined by `match`). */
	include = $state<number[]>([]);
	/** Tag ids the list must not carry, whatever the match. */
	exclude = $state<number[]>([]);
	/** Songs with no tag. Exclusive with included tags. */
	untagged = $state(false);
	match = $state<TagMatch>("all");

	constructor(initial: { include?: number[]; exclude?: number[]; untagged?: boolean; match?: TagMatch } = {}) {
		this.include = initial.include ?? [];
		this.exclude = initial.exclude ?? [];
		this.untagged = initial.untagged ?? false;
		this.match = initial.match ?? "all";
	}

	/** Included and excluded ids that still exist (a deleted tag drops out). */
	readonly included = $derived(this.include.filter((id) => tagStore.ids.has(id)));
	readonly excluded = $derived(this.exclude.filter((id) => tagStore.ids.has(id)));

	readonly tagFiltering = $derived(this.untagged || this.included.length > 0 || this.excluded.length > 0);

	stateOf(id: number): "include" | "exclude" | null {
		if (this.included.includes(id)) return "include";
		if (this.excluded.includes(id)) return "exclude";
		return null;
	}

	/** Click: include, or back to nothing. Including ends Untagged. */
	toggleInclude(id: number) {
		const state = this.stateOf(id);
		this.exclude = this.exclude.filter((x) => x !== id);
		this.include = state === "include" ? this.include.filter((x) => x !== id) : [...this.include.filter((x) => x !== id), id];
		if (state !== "include") this.untagged = false;
	}

	/** Right-click, the minus button or `-`: exclude, or back to nothing. */
	toggleExclude(id: number) {
		const state = this.stateOf(id);
		this.include = this.include.filter((x) => x !== id);
		this.exclude = state === "exclude" ? this.exclude.filter((x) => x !== id) : [...this.exclude.filter((x) => x !== id), id];
	}

	/** Untagged leaves no tag to include, so it clears the included ones. */
	toggleUntagged() {
		this.untagged = !this.untagged;
		if (this.untagged) this.include = [];
	}

	clearTags() {
		this.include = [];
		this.exclude = [];
		this.untagged = false;
	}

	/** Whether a song passes the tag filter. */
	passesTags(trackId: number): boolean {
		if (!this.tagFiltering) return true;
		const ids = tagStore.idsFor(trackId);
		if (this.untagged) return ids.length === 0;
		if (this.excluded.some((id) => ids.includes(id))) return false;
		const inc = this.included;
		if (inc.length === 0) return true;
		switch (this.match) {
			case "any":
				return inc.some((id) => ids.includes(id));
			case "all":
				return inc.every((id) => ids.includes(id));
			case "exact":
				return ids.length === inc.length && inc.every((id) => ids.includes(id));
		}
	}
}
