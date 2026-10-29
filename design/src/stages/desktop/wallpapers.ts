import type { WallpaperId } from "./desktop-settings.svelte";

/*
 * Generated wallpapers (L3: no downloaded images). Each is a CSS `background`
 * value drawn over the whole desktop; the Mica layer redraws the same value
 * at desktop size behind a window, so both line up.
 */

export type Wallpaper = { id: WallpaperId; label: string; css: string };

const bloomDark = [
	// Petals: soft lobes fanning out from one centre, Windows 11 "bloom" style.
	"radial-gradient(ellipse 22% 40% at 41% 56%, rgb(126 176 255 / 0.95), rgb(60 110 245 / 0.55) 45%, transparent 72%)",
	"radial-gradient(ellipse 22% 40% at 59% 56%, rgb(150 196 255 / 0.9), rgb(70 120 245 / 0.5) 45%, transparent 72%)",
	"radial-gradient(ellipse 34% 24% at 50% 46%, rgb(185 215 255 / 0.85), rgb(80 135 250 / 0.45) 50%, transparent 75%)",
	"radial-gradient(ellipse 30% 30% at 50% 70%, rgb(40 90 230 / 0.9), transparent 70%)",
	"conic-gradient(from 210deg at 50% 62%, transparent 0deg, rgb(35 85 225 / 0.55) 40deg, transparent 80deg, rgb(70 130 255 / 0.45) 140deg, transparent 180deg, rgb(35 85 225 / 0.5) 240deg, transparent 290deg)",
	"radial-gradient(130% 85% at 50% 115%, rgb(14 60 175), transparent 62%)",
	"radial-gradient(90% 70% at 50% 0%, rgb(8 18 54), transparent 70%)",
	"rgb(5 12 34)",
].join(", ");

const bloomLight = [
	"radial-gradient(ellipse 22% 40% at 41% 56%, rgb(120 170 255 / 0.85), rgb(150 190 255 / 0.5) 45%, transparent 72%)",
	"radial-gradient(ellipse 22% 40% at 59% 56%, rgb(100 155 250 / 0.85), rgb(150 190 255 / 0.45) 45%, transparent 72%)",
	"radial-gradient(ellipse 34% 24% at 50% 46%, rgb(70 125 240 / 0.75), rgb(140 185 255 / 0.4) 50%, transparent 75%)",
	"radial-gradient(ellipse 30% 30% at 50% 70%, rgb(40 100 230 / 0.6), transparent 70%)",
	"conic-gradient(from 210deg at 50% 62%, transparent 0deg, rgb(90 145 245 / 0.4) 40deg, transparent 80deg, rgb(120 170 255 / 0.35) 140deg, transparent 180deg, rgb(90 145 245 / 0.35) 240deg, transparent 290deg)",
	"radial-gradient(130% 85% at 50% 115%, rgb(160 196 245), transparent 62%)",
	"linear-gradient(rgb(232 240 252), rgb(214 228 248))",
].join(", ");

const macos = [
	"radial-gradient(60% 55% at 15% 85%, rgb(255 128 80 / 0.95), transparent 70%)",
	"radial-gradient(55% 60% at 85% 15%, rgb(105 85 255 / 0.9), transparent 70%)",
	"radial-gradient(50% 50% at 75% 85%, rgb(255 75 155 / 0.85), transparent 70%)",
	"radial-gradient(45% 45% at 30% 25%, rgb(40 160 255 / 0.7), transparent 70%)",
	"linear-gradient(135deg, rgb(28 34 110), rgb(120 44 140) 50%, rgb(235 130 80))",
].join(", ");

const busy = [
	// High-contrast detail everywhere, so any blur behind a window is obvious.
	"repeating-linear-gradient(90deg, rgb(255 255 255 / 0.85) 0 4px, transparent 4px 56px)",
	"repeating-linear-gradient(0deg, rgb(0 0 0 / 0.7) 0 3px, transparent 3px 44px)",
	"radial-gradient(circle at 20% 30%, rgb(255 230 0) 0 60px, transparent 61px)",
	"radial-gradient(circle at 70% 65%, rgb(0 230 160) 0 90px, transparent 91px)",
	"radial-gradient(circle at 85% 20%, rgb(255 60 200) 0 70px, transparent 71px)",
	"repeating-conic-gradient(from 0deg at 45% 50%, rgb(255 59 48) 0 12deg, rgb(255 204 0) 12deg 24deg, rgb(52 199 89) 24deg 36deg, rgb(0 122 255) 36deg 48deg, rgb(175 82 222) 48deg 60deg)",
].join(", ");

export const WALLPAPERS: readonly Wallpaper[] = [
	{ id: "bloom-dark", label: "Bloom (dark)", css: bloomDark },
	{ id: "bloom-light", label: "Bloom (light)", css: bloomLight },
	{ id: "macos", label: "macOS gradient", css: macos },
	{ id: "plain-dark", label: "Plain dark", css: "rgb(28 28 31)" },
	{ id: "plain-light", label: "Plain light", css: "rgb(233 233 236)" },
	{ id: "busy", label: "Busy (shows blur)", css: busy },
];

/** The CSS background for a wallpaper id; `image` needs the picked image's object URL. */
export function wallpaperCss(id: WallpaperId, imageUrl: string | null): string {
	if (id === "image" && imageUrl) return `rgb(0 0 0) url("${imageUrl}") center / cover no-repeat`;
	return (WALLPAPERS.find((wallpaper) => wallpaper.id === id) ?? WALLPAPERS[0]).css;
}
