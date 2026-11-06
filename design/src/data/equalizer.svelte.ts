/**
 * A fake ten-band equaliser, after the app's `src/lib/equalizer.svelte.ts`:
 * the same presets, range, labels and store shape, so the panel built on it
 * ports over unchanged. Nothing is heard in the lab; the fake analyser bends
 * its spectrum by the curve instead (`data/analyser.ts`), so moving a band
 * shows in the Sound tab's spectrum right above the curve (S27a).
 *
 * Also holds `normalize`, the app's loudness normalisation switch ("Even out
 * track volume" in Settings), because the panel shows it under the curve.
 *
 * Beyond the app (S27, L28): `bypassed` (hold to compare; not saved, the
 * curve itself is untouched), `customPresets` (curves the user named,
 * saved), and `headroom` (a big boost is on, so the app would lower the
 * overall level to make room). All three need the real core to mean
 * anything audible; see REPLICATION.md.
 *
 * Also `detailed` (S28b): which layer the panel shows, Simple (three
 * sliders over band groups, `SIMPLE_GROUPS`) or Detailed (the ten bands).
 * Both edit the same `gains`; the layer is only a view, so it is saved but
 * never changes the sound.
 *
 * Saved under `design-lab:equalizer`. URL parameters set a state for one
 * visit, for screenshots, without saving: `?eq=<preset slug>` applies that
 * preset and switches the EQ on (`bass-boost`, `vocal`, ...); `?eqOff=1`
 * switches it off; `?eqDetailed=1|0` picks the layer.
 */

/** How far a band may be pushed, matching the app (and `equalizer.rs`). */
export const MAX_GAIN_DB = 12;

/** Every gain lands on a half dB: finer than anyone can hear, coarse enough to read. */
export const GAIN_STEP_DB = 0.5;

/**
 * The band centres in Hz, low to high, one octave apart. The app reads them
 * from the backend; these are the core's ISO octave centres (`CENTRES` in
 * `src-tauri/core/src/equalizer.rs`).
 */
export const CENTRES: readonly number[] = [31.5, 63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

export type Preset = {
	name: string;
	/** One gain per band, low to high. */
	gains: number[];
};

/** The app's presets, verbatim (named for what they do; kept gentle). */
export const PRESETS: Preset[] = [
	{ name: "Flat", gains: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
	{ name: "Bass boost", gains: [6, 5, 4, 2, 0, 0, 0, 0, 0, 0] },
	{ name: "Vocal", gains: [-2, -2, -1, 1, 3, 3, 2, 1, 0, -1] },
	{ name: "Treble", gains: [0, 0, 0, 0, 0, 1, 2, 4, 5, 5] },
	{ name: "Loudness", gains: [5, 4, 2, 0, -1, -1, 0, 2, 4, 5] },
	{ name: "Electronic", gains: [4, 3, 1, 0, -1, 0, 1, 2, 3, 4] },
	{ name: "Rock", gains: [3, 2, 0, -1, -1, 1, 2, 3, 3, 2] },
];

export type SimpleGroup = {
	label: string;
	/** The first band the group moves. */
	from: number;
	/** One weight per band from `from`: how much of the slider's value that band takes. */
	weights: readonly number[];
};

/**
 * The Simple layer's three sliders and the bands each one moves (S28b),
 * named for what a listener hears rather than for frequencies:
 *
 * - Bass, 31.5-250 Hz: weights 1, 1, 0.7, 0.4. Full on the sub and kick
 *   octaves, easing off towards 250 Hz, where body turns into mud and the
 *   voice begins.
 * - Voice, 500 Hz-2 kHz: weights 1, 1, 1. Where speech and the lead sit;
 *   even, since all three carry it.
 * - Treble, 4-16 kHz: weights 0.5, 0.85, 1. Full on air and cymbals,
 *   easing off towards 4 kHz, where presence turns harsh.
 *
 * The tapers meet the neighbouring group at half strength or less, so two
 * sliders pushed the same way never pile up into a bump at the seam.
 *
 * A slider sets its bands to value × weight; the value it shows is read
 * back from the bands as the least-squares fit of the weights
 * (Σ g·w / Σ w²), so a curve the slider made reads back exactly (checked
 * for every half dB in range), and any other curve (a preset, a Detailed
 * edit) shows as its closest group level.
 */
export const SIMPLE_GROUPS: readonly SimpleGroup[] = [
	{ label: "Bass", from: 0, weights: [1, 1, 0.7, 0.4] },
	{ label: "Voice", from: 4, weights: [1, 1, 1] },
	{ label: "Treble", from: 7, weights: [0.5, 0.85, 1] },
];

/** A short label for a centre frequency: 63, 1k, 16k (the app's). */
export function bandLabel(hz: number): string {
	if (hz >= 1000) {
		const k = hz / 1000;
		return `${Number.isInteger(k) ? k : k.toFixed(1)}k`;
	}
	return `${Math.round(hz)}`;
}

/** "Bass boost" → "bass-boost", for `?eq=`. */
export function presetSlug(name: string): string {
	return name.toLowerCase().replace(/\s+/g, "-");
}

const KEY = "design-lab:equalizer";

/** Above this boost the panel says the level is lowered to make room. */
export const HEADROOM_DB = 6;

/** A saved name never runs longer than a chip should. */
export const PRESET_NAME_MAX = 24;

type Saved = { gains?: number[]; enabled?: boolean; normalize?: boolean; custom?: Preset[]; detailed?: boolean };

function isGains(value: unknown): value is number[] {
	return (
		Array.isArray(value) &&
		value.length === CENTRES.length &&
		value.every((g) => typeof g === "number" && Number.isFinite(g))
	);
}

function clampGain(db: number): number {
	return Math.max(-MAX_GAIN_DB, Math.min(MAX_GAIN_DB, db));
}

/** Clamped and on the half-dB grid, rounding halves away from 0 so a cut mirrors a boost. */
function snapGain(db: number): number {
	const clamped = clampGain(db);
	return (Math.sign(clamped) * Math.round(Math.abs(clamped) / GAIN_STEP_DB) * GAIN_STEP_DB) || 0;
}

function read(): Saved {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		if (typeof raw !== "object" || raw === null) return {};
		const saved = raw as Record<string, unknown>;
		const custom = Array.isArray(saved.custom)
			? (saved.custom as unknown[]).flatMap((p) => {
					const preset = p as Record<string, unknown> | null;
					return preset && typeof preset.name === "string" && preset.name.trim() && isGains(preset.gains)
						? [{ name: preset.name.trim().slice(0, PRESET_NAME_MAX), gains: preset.gains.map(clampGain) }]
						: [];
				})
			: undefined;
		return {
			gains: isGains(saved.gains) ? saved.gains.map(clampGain) : undefined,
			custom,
			enabled: typeof saved.enabled === "boolean" ? saved.enabled : undefined,
			normalize: typeof saved.normalize === "boolean" ? saved.normalize : undefined,
			detailed: typeof saved.detailed === "boolean" ? saved.detailed : undefined,
		};
	} catch {
		return {};
	}
}

class FakeEqualizer {
	#saved: Saved = read();

	/** The URL wins for this visit only: a screenshot must not overwrite the user's curve. */
	#urlPreset = (() => {
		const slug = new URLSearchParams(location.search).get("eq");
		return slug === null ? undefined : PRESETS.find((p) => presetSlug(p.name) === slug);
	})();
	#urlOff = new URLSearchParams(location.search).get("eqOff") === "1";
	#urlDetailed = new URLSearchParams(location.search).get("eqDetailed");

	gains = $state<number[]>(this.#urlPreset ? [...this.#urlPreset.gains] : (this.#saved.gains ?? new Array(CENTRES.length).fill(0)));
	enabled = $state<boolean>(this.#urlOff ? false : this.#urlPreset ? true : (this.#saved.enabled ?? false));
	/** Loudness normalisation on or off; the app's default is on. */
	normalize = $state<boolean>(this.#saved.normalize ?? true);

	/** The Detailed layer (ten bands) instead of the Simple one (three sliders); Simple by default. */
	detailed = $state<boolean>(
		this.#urlDetailed === "1" ? true : this.#urlDetailed === "0" ? false : (this.#saved.detailed ?? false),
	);

	/** Curves the user saved by name, after the built-in presets. */
	customPresets = $state<Preset[]>(this.#saved.custom ?? []);
	/** True while Compare is held: the curve is skipped, not changed. */
	bypassed = $state(false);

	/** Which preset the current curve matches, if any: a built-in first, then a saved one. */
	readonly activePreset = $derived(
		[...PRESETS, ...this.customPresets].find((preset) => preset.gains.every((gain, i) => gain === this.gains[i]))?.name ??
			null,
	);

	/** True when the curve would do nothing even if switched on. */
	readonly isFlat = $derived(this.gains.every((gain) => gain === 0));

	/** Whether the curve is set to change anything: on, and not flat (Compare aside). */
	readonly shaping = $derived(this.enabled && !this.isFlat);

	/** Whether the curve changes the sound this instant: shaping, and Compare not held. */
	readonly audible = $derived(this.shaping && !this.bypassed);

	/** The biggest boost, in dB; 0 when every band cuts or sits flat. */
	readonly maxBoost = $derived(Math.max(0, ...this.gains));

	/** A boost big enough that the app would lower the overall level to make room. */
	readonly headroom = $derived(this.enabled && this.maxBoost > HEADROOM_DB);

	setBand(index: number, db: number) {
		const snapped = Math.round(clampGain(db) / GAIN_STEP_DB) * GAIN_STEP_DB;
		// A new array rather than a mutation, so `$derived` sees the change.
		this.gains = this.gains.map((gain, i) => (i === index ? snapped : gain));
		this.#save({ gains: this.gains });
	}

	/** A Simple slider's value, read back from its bands (see `SIMPLE_GROUPS`). */
	groupGain(group: SimpleGroup): number {
		let sum = 0;
		let norm = 0;
		group.weights.forEach((w, k) => {
			sum += this.gains[group.from + k] * w;
			norm += w * w;
		});
		return snapGain(sum / norm);
	}

	/** Move a Simple slider: its bands become `db` × their weights, the rest stay. */
	setGroup(group: SimpleGroup, db: number) {
		const value = snapGain(db);
		this.gains = this.gains.map((gain, i) => {
			const k = i - group.from;
			return k >= 0 && k < group.weights.length ? snapGain(value * group.weights[k]) : gain;
		});
		this.#save({ gains: this.gains });
	}

	setDetailed(on: boolean) {
		this.detailed = on;
		this.#save({ detailed: on });
	}

	applyPreset(preset: Preset) {
		this.gains = [...preset.gains];
		this.#save({ gains: this.gains });
	}

	reset() {
		this.applyPreset(PRESETS[0]);
	}

	setEnabled(on: boolean) {
		this.enabled = on;
		this.#save({ enabled: on });
	}

	/**
	 * Save the current curve under `name`. A saved name that exists is
	 * overwritten (the user is refining it); a built-in's name gets a number,
	 * so "Rock" stays the app's Rock. Returns the name used, or null.
	 */
	savePreset(name: string): string | null {
		let clean = name.trim().replace(/\s+/g, " ").slice(0, PRESET_NAME_MAX);
		if (!clean) return null;
		if (PRESETS.some((p) => p.name.toLowerCase() === clean.toLowerCase())) clean = `${clean} 2`.slice(0, PRESET_NAME_MAX);
		const preset = { name: clean, gains: [...this.gains] };
		const at = this.customPresets.findIndex((p) => p.name.toLowerCase() === clean.toLowerCase());
		this.customPresets = at >= 0 ? this.customPresets.map((p, i) => (i === at ? preset : p)) : [...this.customPresets, preset];
		this.#save({ custom: this.customPresets });
		return clean;
	}

	removePreset(name: string) {
		this.customPresets = this.customPresets.filter((p) => p.name !== name);
		this.#save({ custom: this.customPresets });
	}

	setNormalize(on: boolean) {
		this.normalize = on;
		this.#save({ normalize: on });
	}

	#save(patch: Saved) {
		this.#saved = { ...this.#saved, ...patch };
		try {
			localStorage.setItem(KEY, JSON.stringify(this.#saved));
		} catch {
			// Private mode or storage full: the curve still applies for this visit.
		}
	}
}

export const equalizer = new FakeEqualizer();
