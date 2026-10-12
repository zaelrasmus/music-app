import { invoke } from "@tauri-apps/api/core";
import { LazyStore } from "@tauri-apps/plugin-store";
import type { Settings } from "$lib/bindings/Settings";

/**
 * This UI's own presentation preferences — and nothing else.
 *
 * The rule for this file: it holds how this particular interface looks —
 * sort orders, the sidebar, which panels show. How the player behaves
 * (volume, repeat, devices, folders) belongs to the core, which saves and
 * restores it for every shell; read it with `coreSettings`. Keeping a copy
 * of those here is how two sources of truth end up quietly disagreeing.
 */
const store = new LazyStore("settings.json");

export async function readSetting<T>(key: string, fallback: T): Promise<T> {
  try {
    return (await store.get<T>(key)) ?? fallback;
  } catch (e) {
    // Preferences are best-effort: a corrupt store must not stop playback.
    console.debug(`could not read setting "${key}"`, e);
    return fallback;
  }
}

export async function writeSetting<T>(key: string, value: T): Promise<void> {
  try {
    await store.set(key, value);
    await store.save();
  } catch (e) {
    console.debug(`could not persist setting "${key}"`, e);
  }
}

/**
 * The player's settings as the core holds them right now.
 *
 * Already applied by the time the window opens: the core restores them
 * itself at startup, so this is for drawing them, never for pushing them back.
 */
export async function coreSettings(): Promise<Settings | null> {
  try {
    return await invoke<Settings>("settings");
  } catch (e) {
    console.debug("could not read the core's settings", e);
    return null;
  }
}
