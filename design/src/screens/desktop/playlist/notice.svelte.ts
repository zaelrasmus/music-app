/**
 * The playlist page's one-line notice (S35b, c, e): an Undo strip after a
 * removal or a deletion, the quiet hint after a drag under another sort
 * ("Switch to Custom order"), and what a fake command did (Export, Change
 * cover). One at a time: a new one replaces the last, as the app's toasts
 * do, so an Undo always means the latest change. It leaves by itself after
 * a few seconds, or once its action runs; the pointer over it holds it.
 *
 * No confirmation dialogs (S35e): the change happens at once and the strip
 * offers the way back, which is faster for the common case and as safe.
 */

export type Notice = {
	message: string;
	/** The strip's button ("Undo", "Switch to Custom order"). */
	action?: { label: string; run: () => void };
};

const STAY_MS = 6000;

class PlaylistNotice {
	current = $state<(Notice & { key: number }) | null>(null);
	#timer: ReturnType<typeof setTimeout> | undefined;
	#key = 0;

	show(notice: Notice) {
		this.current = { ...notice, key: ++this.#key };
		this.#arm();
	}

	/** The pointer is over it: no leaving until it goes. */
	hold() {
		clearTimeout(this.#timer);
	}

	release() {
		if (this.current) this.#arm();
	}

	run() {
		const action = this.current?.action;
		this.dismiss();
		action?.run();
	}

	dismiss() {
		clearTimeout(this.#timer);
		this.current = null;
	}

	#arm() {
		clearTimeout(this.#timer);
		this.#timer = setTimeout(() => (this.current = null), STAY_MS);
	}
}

export const playlistNotice = new PlaylistNotice();
