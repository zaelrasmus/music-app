/**
 * The lab's right panel: one panel beside the main view with four tabs
 * (Queue, Lyrics, Details, Sound; three when Sound lives in Details), after
 * the app's docked `queue-panel.svelte`.
 *
 * Behaviour, the lab's open question:
 * - `docked`: takes real width; the main view narrows.
 * - `floating`: overlays the main view only, with a shadow.
 * - `hybrid` (default): docked while the main view keeps at least `minMain`
 *   px, floating otherwise. The layout measures and reports which one
 *   applies (`floatingNow`), so the lab section can show it.
 *
 * Persisted (`design-lab:right-panel`) so a reload comes back to the same
 * board. URL parameters set a state for one visit, for screenshots:
 * `?rightPanel=queue|lyrics|details|sound|closed`,
 * `&rightPanelMode=docked|floating|hybrid`, `&rightPanelQueue=next|history`
 * (the Queue tab's view), `&historyQuery=<text>` (Recently played's search),
 * `&rightPanelFrame=region|card`,
 * `&rightPanelTint=0..10` (the cover tint on Queue and Details, %),
 * `&rightPanelTop=1|0` (the region reaches the title bar),
 * `&rightPanelLyricsBg=spotlight|mono|cover|plain`,
 * `&rightPanelSoundColour=mono|cover`, `&rightPanelSound=tab|details`
 * (where Sound lives), `&rightPanelSoundOpen=1` (Details' Sound section
 * open), `&rightPanelMeters=segments|lines`. Not `panel`: the stage's
 * `?panel=0` hides the lab toolbar.
 */

export type PanelTab = "queue" | "lyrics" | "details" | "sound";
export type PanelBehaviour = "docked" | "floating" | "hybrid";
/** The Queue tab's two ends of one timeline: what comes next, what already played. */
export type QueueView = "next" | "history";
/**
 * What the docked panel looks like (floating is always a card):
 * - `region` (default): an area of the window, full height and flush with its
 *   right edge like the sidebar on the left, set apart by a slightly different
 *   tone only. No gap, no radius, no line.
 * - `card`: an object inset `CARD_GAP` with rounded corners on a lifted
 *   surface. Tried first (L10); read as a giant selected row (L11).
 */
export type PanelFrame = "region" | "card";

export const TABS: readonly PanelTab[] = ["queue", "lyrics", "details", "sound"];
export const BEHAVIOURS: readonly PanelBehaviour[] = ["docked", "floating", "hybrid"];
export const FRAMES: readonly PanelFrame[] = ["region", "card"];

/**
 * What sits behind the Lyrics tab (L15), a candidate Settings → Appearance
 * choice:
 * - `spotlight` (default): no colour; a soft band of light where the sung
 *   line is kept (40% down), gone while the follow is paused.
 * - `mono`: the cover blurred as `cover`, in greyscale: texture, no colour.
 * - `cover`: the app's lyrics screen backdrop (blurred cover, 40%).
 * - `plain`: nothing behind the type.
 */
export type LyricsBackdrop = "spotlight" | "mono" | "cover" | "plain";
export const LYRICS_BACKDROPS: readonly LyricsBackdrop[] = ["spotlight", "mono", "cover", "plain"];
export const TAB_LABELS: Record<PanelTab, string> = { queue: "Queue", lyrics: "Lyrics", details: "Details", sound: "Sound" };

/**
 * The Sound tab's colour (S23a), a lab choice:
 * - `mono` (default): the theme's foreground and muted foreground only (S2).
 * - `cover`: Studio's palette for the playing track on the lit parts (beat
 *   lights, spectrum, meters); everything else stays monochrome.
 */
export type SoundColour = "mono" | "cover";
export const SOUND_COLOURS: readonly SoundColour[] = ["mono", "cover"];

/**
 * Where Sound lives (S24c), a lab choice:
 * - `tab` (default): its own fourth tab.
 * - `details`: a collapsible section under the track facts in Details; the
 *   tab strip drops to three tabs.
 */
export type SoundPlace = "tab" | "details";
export const SOUND_PLACES: readonly SoundPlace[] = ["tab", "details"];

/**
 * The Meters section's look (S24d): Studio's LED ladders (`segments`,
 * default) or the older two thin lines (`lines`). Never both: they show the
 * same data.
 */
export type MetersStyle = "segments" | "lines";
export const METERS_STYLES: readonly MetersStyle[] = ["segments", "lines"];

export const MIN_WIDTH = 280;
export const MAX_WIDTH = 480;
export const DEFAULT_WIDTH = 320;

/** Hybrid's threshold: the narrowest main view the docked panel may leave. */
export const MIN_MAIN_MIN = 480;
export const MIN_MAIN_MAX = 800;
const DEFAULT_MIN_MAIN = 600;

/**
 * The cover tint behind Queue and Details, in percent. Lyrics always has the
 * lyrics screen's 40%; the others match the rest of the app by default (0),
 * and the lab can try a darker tint up to 10% (L13).
 */
export const QUIET_TINT_MAX = 10;
export const LYRICS_TINT = 40;

/** A card's distance from the window's edges and, docked, from the main view. */
export const CARD_GAP = 8;

/** Open and close length in ms; reduced motion fades for 100 ms instead. */
export const DURATION = 220;

const KEY = "design-lab:right-panel";

type Saved = {
	open?: boolean;
	tab?: PanelTab;
	behaviour?: PanelBehaviour;
	frame?: PanelFrame;
	quietTint?: number;
	reachTop?: boolean;
	lyricsBackdrop?: LyricsBackdrop;
	soundColour?: SoundColour;
	soundPlace?: SoundPlace;
	soundOpen?: boolean;
	meters?: MetersStyle;
	width?: number;
	minMain?: number;
};

function read(): Saved {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		if (typeof raw !== "object" || raw === null) return {};
		const saved = raw as Record<string, unknown>;
		const number = (value: unknown) => (typeof value === "number" && Number.isFinite(value) ? value : undefined);
		return {
			open: typeof saved.open === "boolean" ? saved.open : undefined,
			tab: TABS.includes(saved.tab as PanelTab) ? (saved.tab as PanelTab) : undefined,
			behaviour: BEHAVIOURS.includes(saved.behaviour as PanelBehaviour) ? (saved.behaviour as PanelBehaviour) : undefined,
			frame: FRAMES.includes(saved.frame as PanelFrame) ? (saved.frame as PanelFrame) : undefined,
			quietTint: number(saved.quietTint),
			reachTop: typeof saved.reachTop === "boolean" ? saved.reachTop : undefined,
			lyricsBackdrop: LYRICS_BACKDROPS.includes(saved.lyricsBackdrop as LyricsBackdrop)
				? (saved.lyricsBackdrop as LyricsBackdrop)
				: undefined,
			soundColour: SOUND_COLOURS.includes(saved.soundColour as SoundColour) ? (saved.soundColour as SoundColour) : undefined,
			soundPlace: SOUND_PLACES.includes(saved.soundPlace as SoundPlace) ? (saved.soundPlace as SoundPlace) : undefined,
			soundOpen: typeof saved.soundOpen === "boolean" ? saved.soundOpen : undefined,
			meters: METERS_STYLES.includes(saved.meters as MetersStyle) ? (saved.meters as MetersStyle) : undefined,
			width: number(saved.width),
			minMain: number(saved.minMain),
		};
	} catch {
		return {};
	}
}

/** `?rightPanel=…`: a tab opens it on that tab, `closed` closes it. */
function fromUrl(): { open: boolean; tab?: PanelTab } | undefined {
	const value = new URLSearchParams(location.search).get("rightPanel");
	if (value === "closed") return { open: false };
	if (TABS.includes(value as PanelTab)) return { open: true, tab: value as PanelTab };
	return undefined;
}

function behaviourFromUrl(): PanelBehaviour | undefined {
	const value = new URLSearchParams(location.search).get("rightPanelMode") as PanelBehaviour | null;
	return value !== null && BEHAVIOURS.includes(value) ? value : undefined;
}

function backdropFromUrl(): LyricsBackdrop | undefined {
	const value = new URLSearchParams(location.search).get("rightPanelLyricsBg") as LyricsBackdrop | null;
	return value !== null && LYRICS_BACKDROPS.includes(value) ? value : undefined;
}

function soundColourFromUrl(): SoundColour | undefined {
	const value = new URLSearchParams(location.search).get("rightPanelSoundColour") as SoundColour | null;
	return value !== null && SOUND_COLOURS.includes(value) ? value : undefined;
}

function soundPlaceFromUrl(): SoundPlace | undefined {
	const value = new URLSearchParams(location.search).get("rightPanelSound") as SoundPlace | null;
	return value !== null && SOUND_PLACES.includes(value) ? value : undefined;
}

function metersFromUrl(): MetersStyle | undefined {
	const value = new URLSearchParams(location.search).get("rightPanelMeters") as MetersStyle | null;
	return value !== null && METERS_STYLES.includes(value) ? value : undefined;
}

function tintFromUrl(): number | undefined {
	const raw = new URLSearchParams(location.search).get("rightPanelTint");
	return raw !== null && /^\d+$/.test(raw) ? Number(raw) : undefined;
}

function frameFromUrl(): PanelFrame | undefined {
	const value = new URLSearchParams(location.search).get("rightPanelFrame") as PanelFrame | null;
	return value !== null && FRAMES.includes(value) ? value : undefined;
}

function clamp(value: number, min: number, max: number) {
	return Math.min(Math.max(Math.round(value), min), max);
}

class RightPanel {
	#saved: Saved = read();
	#url = fromUrl();

	#open = $state(this.#url?.open ?? this.#saved.open ?? false);
	#tab = $state<PanelTab>(this.#url?.tab ?? this.#saved.tab ?? "queue");
	#behaviour = $state<PanelBehaviour>(behaviourFromUrl() ?? this.#saved.behaviour ?? "hybrid");
	#frame = $state<PanelFrame>(frameFromUrl() ?? this.#saved.frame ?? "region");
	#quietTint = $state(clamp(tintFromUrl() ?? this.#saved.quietTint ?? 0, 0, QUIET_TINT_MAX));
	#reachTop = $state<boolean>(
		new URLSearchParams(location.search).has("rightPanelTop")
			? new URLSearchParams(location.search).get("rightPanelTop") === "1"
			: (this.#saved.reachTop ?? true),
	);

	#lyricsBackdrop = $state<LyricsBackdrop>(backdropFromUrl() ?? this.#saved.lyricsBackdrop ?? "spotlight");
	#soundColour = $state<SoundColour>(soundColourFromUrl() ?? this.#saved.soundColour ?? "mono");
	#soundPlace = $state<SoundPlace>(soundPlaceFromUrl() ?? this.#saved.soundPlace ?? "tab");
	#soundOpen = $state<boolean>(
		new URLSearchParams(location.search).get("rightPanelSoundOpen") === "1" || (this.#saved.soundOpen ?? false),
	);
	#meters = $state<MetersStyle>(metersFromUrl() ?? this.#saved.meters ?? "segments");

	constructor() {
		// A saved or URL tab of "sound" in Details mode lands on its new home,
		// for this visit only (nothing is saved until the user moves).
		if (this.#tab === "sound" && this.#soundPlace === "details") {
			this.#tab = "details";
			this.#soundOpen = true;
		}
	}

	/** Whether the panel runs up into the title bar right now; set by the panel, read by the title bar. */
	raisedNow = $state(false);
	#width = $state(clamp(this.#saved.width ?? DEFAULT_WIDTH, MIN_WIDTH, MAX_WIDTH));
	#minMain = $state(clamp(this.#saved.minMain ?? DEFAULT_MIN_MAIN, MIN_MAIN_MIN, MIN_MAIN_MAX));

	/** True while the edge is dragged: width follows the pointer without a transition. */
	resizing = $state(false);

	/** Whether the panel overlays the view right now; set by the layout that measures it. */
	floatingNow = $state(false);

	/** Kept across tab switches for this visit; not saved, so a reload starts on Up next. */
	queueView = $state<QueueView>(new URLSearchParams(location.search).get("rightPanelQueue") === "history" ? "history" : "next");

	/** Recently played's search, kept with the view for this visit; `?historyQuery=` sets it. */
	historyQuery = $state(new URLSearchParams(location.search).get("historyQuery") ?? "");

	get open(): boolean {
		return this.#open;
	}

	set open(value: boolean) {
		this.#open = value;
		this.#save({ open: value });
	}

	/** The tab shown, and the one the title bar button brings back. */
	get tab(): PanelTab {
		return this.#tab;
	}

	/**
	 * "sound" while Sound lives in Details opens Details with the section
	 * open, so callers keep naming the tab they mean.
	 */
	set tab(value: PanelTab) {
		if (value === "sound" && this.#soundPlace === "details") {
			this.#tab = "details";
			this.soundOpen = true;
			this.#save({ tab: "details" });
			return;
		}
		this.#tab = value;
		this.#save({ tab: value });
	}

	/** The tabs in the strip: Sound's own tab only while it is not in Details. */
	get tabs(): readonly PanelTab[] {
		return this.#soundPlace === "details" ? TABS.filter((tab) => tab !== "sound") : TABS;
	}

	get behaviour(): PanelBehaviour {
		return this.#behaviour;
	}

	set behaviour(value: PanelBehaviour) {
		this.#behaviour = value;
		this.#save({ behaviour: value });
	}

	get frame(): PanelFrame {
		return this.#frame;
	}

	set frame(value: PanelFrame) {
		this.#frame = value;
		this.#save({ frame: value });
	}

	/** The cover tint behind Queue and Details, 0 to `QUIET_TINT_MAX` percent. */
	get quietTint(): number {
		return this.#quietTint;
	}

	set quietTint(value: number) {
		this.#quietTint = clamp(value, 0, QUIET_TINT_MAX);
		this.#save({ quietTint: this.#quietTint });
	}

	/**
	 * Docked region only: the panel runs up to the window's top edge, its tabs
	 * in the title bar's row beside the window buttons, so the right side is one
	 * column top to bottom (L13). A card or a floating panel never does.
	 */
	get reachTop(): boolean {
		return this.#reachTop;
	}

	set reachTop(value: boolean) {
		this.#reachTop = value;
		this.#save({ reachTop: value });
	}

	get lyricsBackdrop(): LyricsBackdrop {
		return this.#lyricsBackdrop;
	}

	set lyricsBackdrop(value: LyricsBackdrop) {
		this.#lyricsBackdrop = value;
		this.#save({ lyricsBackdrop: value });
	}

	get soundColour(): SoundColour {
		return this.#soundColour;
	}

	set soundColour(value: SoundColour) {
		this.#soundColour = value;
		this.#save({ soundColour: value });
	}

	get soundPlace(): SoundPlace {
		return this.#soundPlace;
	}

	/** Moving Sound into Details while its tab shows keeps it in view: Details, section open. */
	set soundPlace(value: SoundPlace) {
		this.#soundPlace = value;
		this.#save({ soundPlace: value });
		if (value === "details" && this.#tab === "sound") this.tab = "sound";
	}

	/** Details' Sound section is open; remembered, closed by default. */
	get soundOpen(): boolean {
		return this.#soundOpen;
	}

	set soundOpen(value: boolean) {
		this.#soundOpen = value;
		this.#save({ soundOpen: value });
	}

	get meters(): MetersStyle {
		return this.#meters;
	}

	set meters(value: MetersStyle) {
		this.#meters = value;
		this.#save({ meters: value });
	}

	/** The space a docked panel leaves on each side: the card's gap, or none. */
	get gap(): number {
		return this.#frame === "card" ? CARD_GAP : 0;
	}

	get width(): number {
		return this.#width;
	}

	set width(value: number) {
		this.#width = clamp(value, MIN_WIDTH, MAX_WIDTH);
	}

	get minMain(): number {
		return this.#minMain;
	}

	set minMain(value: number) {
		this.#minMain = clamp(value, MIN_MAIN_MIN, MIN_MAIN_MAX);
		this.#save({ minMain: this.#minMain });
	}

	/**
	 * True when `tab` is the one showing; for `aria-pressed` on its buttons.
	 * In Details mode "sound" shows when Details does with the section open.
	 */
	showing(tab: PanelTab): boolean {
		if (tab === "sound" && this.#soundPlace === "details") {
			return this.#open && this.#tab === "details" && this.#soundOpen;
		}
		return this.#open && this.#tab === tab;
	}

	/**
	 * Asks the Equalizer section to scroll itself into view: a counter, so
	 * the section (mounted now or once the tab opens) can tell a new request
	 * from one it already took (`takeEqualizerRequest`).
	 */
	#eqRequest = $state(0);
	#eqTaken = 0;

	/** True while the Sound content, and so the equalizer, is on screen; for the player bar's EQ button. */
	get showingEqualizer(): boolean {
		return this.showing("sound");
	}

	/** Open on the equalizer: the Sound tab, or Details with its Sound section open (the `tab` setter decides). */
	focusEqualizer() {
		this.tab = "sound";
		this.open = true;
		this.#eqRequest += 1;
	}

	/** The player bar's EQ button: same rule as the tab buttons, open on it or close when it shows. */
	toggleEqualizer() {
		if (this.showingEqualizer) this.open = false;
		else this.focusEqualizer();
	}

	/**
	 * True once per `focusEqualizer()` call. Reactive: read in an effect, the
	 * section reruns when a new request comes while it is already mounted.
	 */
	takeEqualizerRequest(): boolean {
		if (this.#eqRequest === this.#eqTaken) return false;
		this.#eqTaken = this.#eqRequest;
		return true;
	}

	/** The same one-shot request for the Queue tab's sleep timer footer (`takeSleepRequest`). */
	#sleepRequest = $state(0);
	#sleepTaken = 0;

	/**
	 * The player bar's sleep status: open the Queue tab with the timer's
	 * choices unfolded. The timer is the tab's fixed footer (S28a), so there
	 * is nothing to scroll to. Never a toggle: it is a status you check, so a
	 * second click must not hide it.
	 */
	focusSleepTimer() {
		this.tab = "queue";
		this.open = true;
		this.#sleepRequest += 1;
	}

	/** True once per `focusSleepTimer()` call; reactive, as `takeEqualizerRequest`. */
	takeSleepRequest(): boolean {
		if (this.#sleepRequest === this.#sleepTaken) return false;
		this.#sleepTaken = this.#sleepRequest;
		return true;
	}

	/** A tab's own button: open on it, or close when it is already showing. */
	toggle(tab: PanelTab) {
		if (this.showing(tab)) {
			this.open = false;
			return;
		}
		this.tab = tab;
		this.open = true;
	}

	/** The title bar button and Ctrl+Alt+B: show or hide, on the last tab. */
	toggleOpen() {
		this.open = !this.#open;
	}

	/**
	 * Hybrid's rule, given the width the main view and a docked panel share.
	 * The panel's width counts whether it is open or not, so opening it never
	 * flips the decision halfway through its own animation.
	 */
	floats(available: number): boolean {
		if (this.#behaviour === "docked") return false;
		if (this.#behaviour === "floating") return true;
		return available - this.#width - 2 * this.gap < this.#minMain;
	}

	/** The drag ended, or a key moved the edge. */
	commit() {
		this.resizing = false;
		this.#save({ width: this.#width });
	}

	resetWidth() {
		this.#width = DEFAULT_WIDTH;
		this.#save({ width: this.#width });
	}

	#save(patch: Saved) {
		this.#saved = { ...this.#saved, ...patch };
		try {
			localStorage.setItem(KEY, JSON.stringify(this.#saved));
		} catch {
			// Private mode or storage full: the choice still applies for this visit.
		}
	}
}

export const rightPanel = new RightPanel();

/**
 * Scroll `el` into view inside its tab's own scroll box only. Not
 * `scrollIntoView`: that also scrolls every clipped ancestor, and the
 * panel's frame (`overflow: hidden`) would slide its tab strip out of
 * sight. `block` "start" puts the element `margin` px under the top; "end"
 * brings its bottom `margin` px above the box's bottom, if it is below.
 */
export function scrollWithinPanel(el: HTMLElement, block: "start" | "end", smooth: boolean, margin = 16) {
	let box = el.parentElement;
	while (box && !/(auto|scroll)/.test(getComputedStyle(box).overflowY)) box = box.parentElement;
	if (!box) return;
	const rect = el.getBoundingClientRect();
	const frame = box.getBoundingClientRect();
	const top =
		block === "start"
			? box.scrollTop + rect.top - frame.top - margin
			: box.scrollTop + Math.max(0, rect.bottom - frame.bottom + margin);
	box.scrollTo({ top, behavior: smooth ? "smooth" : "auto" });
}
