/**
 * The wallpaper image picked from disk, kept in IndexedDB
 * (`design-lab-desktop` / `files` / `wallpaper`) so it survives reloads.
 * Never uploaded anywhere; the lab only shows it through an object URL.
 */

const DB = "design-lab-desktop";
const STORE = "files";
const KEY = "wallpaper";

function open(): Promise<IDBDatabase> {
	return new Promise((resolve, reject) => {
		const request = indexedDB.open(DB, 1);
		request.onupgradeneeded = () => request.result.createObjectStore(STORE);
		request.onsuccess = () => resolve(request.result);
		request.onerror = () => reject(request.error);
	});
}

async function run<T>(mode: IDBTransactionMode, action: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
	const db = await open();
	try {
		return await new Promise<T>((resolve, reject) => {
			const request = action(db.transaction(STORE, mode).objectStore(STORE));
			request.onsuccess = () => resolve(request.result);
			request.onerror = () => reject(request.error);
		});
	} finally {
		db.close();
	}
}

class WallpaperImage {
	/** Object URL of the stored image, or null. */
	url = $state<string | null>(null);
	/** Set when IndexedDB failed (private mode, quota); shown in the lab panel. */
	error = $state<string | null>(null);
	#loaded = false;

	/** Load the stored image once per page. */
	async load() {
		if (this.#loaded) return;
		this.#loaded = true;
		try {
			const blob = await run<unknown>("readonly", (store) => store.get(KEY));
			if (blob instanceof Blob) this.#show(blob);
		} catch (error) {
			this.error = `Could not read the saved image: ${String(error)}`;
		}
	}

	async pick(file: File) {
		this.#show(file);
		try {
			await run("readwrite", (store) => store.put(file, KEY));
			this.error = null;
		} catch (error) {
			this.error = `Shown, but not saved for the next visit: ${String(error)}`;
		}
	}

	async remove() {
		this.#show(null);
		try {
			await run("readwrite", (store) => store.delete(KEY));
			this.error = null;
		} catch (error) {
			this.error = `Could not delete the saved image: ${String(error)}`;
		}
	}

	#show(blob: Blob | null) {
		if (this.url) URL.revokeObjectURL(this.url);
		this.url = blob ? URL.createObjectURL(blob) : null;
	}
}

export const wallpaperImage = new WallpaperImage();
