import type { TitlebarStyle } from "./desktop-settings.svelte";

/** Window chrome sizes in CSS pixels. Approximate Windows 11 and macOS Sonoma. */

/** Height of the title bar the stage draws above the content (0: none drawn). */
export const TITLEBAR_HEIGHT: Record<TitlebarStyle, number> = { windows: 32, macos: 28, custom: 0, none: 0 };

/** Same for the extra windows: a slimmer bar in the Windows style. */
export const EXTRA_TITLEBAR_HEIGHT: Record<TitlebarStyle, number> = { windows: 30, macos: 28, custom: 0, none: 0 };

/** Space the screen reserves at the top in the "custom" style (`--lab-titlebar-height`). */
export const CUSTOM_TITLEBAR_HEIGHT = 36;

/** Corner radius of a restored window. */
export const WINDOW_RADIUS: Record<TitlebarStyle, number> = { windows: 8, macos: 10, custom: 8, none: 8 };

/** Bottom of the screen taken by the taskbar (Windows) or the dock (macOS, with its margin). */
export const TASKBAR_HEIGHT = 48;
export const DOCK_HEIGHT = 74;

export const MAIN_MIN_SIZE = { w: 480, h: 320 } as const;

export const SIZE_PRESETS = [
	{ w: 1024, h: 700 },
	{ w: 1280, h: 800 },
	{ w: 1440, h: 900 },
] as const;

/** Anything a pointer can use; window drags never start on these. */
export const INTERACTIVE =
	"button, a, input, select, textarea, label, summary, [role='button'], [role='slider'], [role='tab'], [contenteditable], [data-no-drag]";
