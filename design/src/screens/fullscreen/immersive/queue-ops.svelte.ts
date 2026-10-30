import { tick } from "svelte";
import { player } from "../../../data/player.svelte";

/**
 * Queue editing shared by the shelf and the "Later" list: drag and drop
 * (one drag can cross from the list to the shelf), keyboard moves that keep
 * focus on the moved item, and "Clear" with an undo.
 */

class QueueDrag {
	/** Queue index being dragged. */
	from = $state<number | null>(null);
	/** Queue index the drop would land before (`queue.length` = the end). */
	before = $state<number | null>(null);

	start(event: DragEvent, index: number) {
		this.from = index;
		event.dataTransfer?.setData("text/plain", String(index));
		if (event.dataTransfer) event.dataTransfer.effectAllowed = "move";
	}

	/** Over a target: before or after it, by which half the pointer is in. */
	over(event: DragEvent, index: number, axis: "x" | "y") {
		if (this.from === null) return;
		event.preventDefault();
		if (event.dataTransfer) event.dataTransfer.dropEffect = "move";
		const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
		const after = axis === "x" ? event.clientX > rect.left + rect.width / 2 : event.clientY > rect.top + rect.height / 2;
		this.before = Math.max(index + (after ? 1 : 0), player.index + 1);
	}

	drop(event: DragEvent) {
		event.preventDefault();
		if (this.from !== null && this.before !== null) moveBefore(this.from, this.before);
		this.end();
	}

	end() {
		this.from = null;
		this.before = null;
	}
}

export const drag = new QueueDrag();

/** Move queue entry `from` so it lands before entry `before`, never ahead of the playing track. */
export function moveBefore(from: number, before: number) {
	if (from <= player.index) return;
	const to = Math.min(Math.max(from < before ? before - 1 : before, player.index + 1), player.queue.length - 1);
	player.move(from, to);
}

/** Keyboard move by `step` places; focus follows the item (`data-qid` on its focus target). */
export async function nudge(from: number, step: number) {
	const id = player.queue[from];
	const to = from + step;
	if (from <= player.index || to <= player.index || to >= player.queue.length) return;
	player.move(from, to);
	await tick();
	document.querySelector<HTMLElement>(`[data-qid="${id}"]`)?.focus();
}

/** "Clear" keeps what it removed for a few seconds, for Undo. */
class Cleared {
	ids = $state<number[] | null>(null);
	#timer: ReturnType<typeof setTimeout> | null = null;

	clear() {
		const rest = player.queue.slice(player.index + 1);
		if (rest.length === 0) return;
		player.clearUpNext();
		this.ids = rest;
		if (this.#timer !== null) clearTimeout(this.#timer);
		this.#timer = setTimeout(() => (this.ids = null), 7000);
	}

	undo() {
		if (!this.ids) return;
		player.queue = [...player.queue, ...this.ids];
		this.dismiss();
	}

	dismiss() {
		if (this.#timer !== null) clearTimeout(this.#timer);
		this.#timer = null;
		this.ids = null;
	}
}

export const cleared = new Cleared();
