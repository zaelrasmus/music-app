/**
 * tokens.json -> CSS.
 *
 * Pure: takes the parsed JSON, returns the stylesheet text. The Vite plugin in
 * vite.config.ts owns the file system and the live reload; keeping this side
 * free of Node APIs lets svelte-check type it.
 *
 * Output, in order:
 *   - per-theme raw variables (`--background`, `--tag-bg-l`, ...) on
 *     `:root` / `[data-theme="light"]` and `[data-theme="dark"]`;
 *   - `--radius` (the base the radius scale multiplies);
 *   - `@theme inline` mapping every colour to a Tailwind colour
 *     (`--color-background: var(--background)` -> `bg-background`);
 *   - `@theme static` with the theme-independent tokens under Tailwind's own
 *     names (`--radius-lg`, `--spacing`, `--font-sans`, `--text-sm`,
 *     `--transition-duration-base`, `--ease-standard`). `static` keeps every
 *     one of them on `:root` even when no utility uses it, so hand-written CSS
 *     can always say `var(--ease-standard)`.
 */

type Themed = { dark: string; light: string };

type FontSize = { size: string; lineHeight?: string };

type Tokens = {
	color: Record<string, Themed>;
	vars?: Record<string, Themed>;
	radius: { base: string; scale: Record<string, number> };
	spacing: { unit: string } & Record<string, string>;
	font: { sans: string; mono?: string; size: Record<string, FontSize> };
	motion: {
		duration: Record<string, string>;
		easing: Record<string, string>;
		default?: { duration?: string; easing?: string };
	};
};

const NAME = /^[a-z0-9][a-z0-9-]*$/;

export class TokenError extends Error {}

function fail(path: string, message: string): never {
	throw new TokenError(`tokens.json: ${path}: ${message}`);
}

function isObject(value: unknown): value is Record<string, unknown> {
	return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** Entries of an object, skipping `$`-prefixed notes and checking the names. */
function entries(value: unknown, path: string): [string, unknown][] {
	if (!isObject(value)) fail(path, "expected an object");
	return Object.entries(value)
		.filter(([key]) => !key.startsWith("$"))
		.map(([key, child]) => {
			if (!NAME.test(key)) fail(`${path}.${key}`, "names use lowercase letters, digits and dashes");
			return [key, child];
		});
}

function text(value: unknown, path: string): string {
	if (typeof value !== "string" || value.trim() === "") fail(path, "expected a non-empty string");
	return value.trim();
}

function themed(value: unknown, path: string): Themed {
	if (!isObject(value)) fail(path, 'expected { "dark": ..., "light": ... }');
	return { dark: text(value.dark, `${path}.dark`), light: text(value.light, `${path}.light`) };
}

function parse(raw: unknown): Tokens {
	if (!isObject(raw)) fail("(root)", "expected an object");

	const color = Object.fromEntries(entries(raw.color, "color").map(([k, v]) => [k, themed(v, `color.${k}`)]));
	const vars = Object.fromEntries(entries(raw.vars ?? {}, "vars").map(([k, v]) => [k, themed(v, `vars.${k}`)]));

	if (!isObject(raw.radius)) fail("radius", "expected an object");
	const scale = Object.fromEntries(
		entries(raw.radius.scale, "radius.scale").map(([k, v]) => {
			if (typeof v !== "number") fail(`radius.scale.${k}`, "expected a number (a multiple of radius.base)");
			return [k, v];
		}),
	);
	const radius = { base: text(raw.radius.base, "radius.base"), scale };

	const spacingEntries = entries(raw.spacing, "spacing").map(([k, v]) => [k, text(v, `spacing.${k}`)] as const);
	const spacing = Object.fromEntries(spacingEntries) as Tokens["spacing"];
	if (!spacing.unit) fail("spacing.unit", "required");

	if (!isObject(raw.font)) fail("font", "expected an object");
	const size = Object.fromEntries(
		entries(raw.font.size, "font.size").map(([k, v]) => {
			if (!isObject(v)) fail(`font.size.${k}`, 'expected { "size": ..., "lineHeight": ... }');
			const entry: FontSize = { size: text(v.size, `font.size.${k}.size`) };
			if (v.lineHeight !== undefined) entry.lineHeight = text(v.lineHeight, `font.size.${k}.lineHeight`);
			return [k, entry];
		}),
	);
	const font: Tokens["font"] = { sans: text(raw.font.sans, "font.sans"), size };
	if (raw.font.mono !== undefined) font.mono = text(raw.font.mono, "font.mono");

	if (!isObject(raw.motion)) fail("motion", "expected an object");
	const duration = Object.fromEntries(
		entries(raw.motion.duration, "motion.duration").map(([k, v]) => [k, text(v, `motion.duration.${k}`)]),
	);
	const easing = Object.fromEntries(
		entries(raw.motion.easing, "motion.easing").map(([k, v]) => [k, text(v, `motion.easing.${k}`)]),
	);
	const motion: Tokens["motion"] = { duration, easing };
	if (raw.motion.default !== undefined) {
		if (!isObject(raw.motion.default)) fail("motion.default", "expected an object");
		const d = raw.motion.default;
		motion.default = {};
		if (d.duration !== undefined) {
			const name = text(d.duration, "motion.default.duration");
			if (!(name in duration)) fail("motion.default.duration", `"${name}" is not a key of motion.duration`);
			motion.default.duration = name;
		}
		if (d.easing !== undefined) {
			const name = text(d.easing, "motion.default.easing");
			if (!(name in easing)) fail("motion.default.easing", `"${name}" is not a key of motion.easing`);
			motion.default.easing = name;
		}
	}

	return { color, vars, radius, spacing, font, motion };
}

function block(selector: string, lines: string[]): string {
	return `${selector} {\n${lines.map((line) => `\t${line}`).join("\n")}\n}\n`;
}

export function compileTokens(raw: unknown): string {
	const t = parse(raw);
	const perTheme = { ...t.color, ...(t.vars ?? {}) };
	const themeLines = (mode: keyof Themed) =>
		Object.entries(perTheme).map(([name, value]) => `--${name}: ${value[mode]};`);

	const inline = Object.keys(t.color).map((name) => `--color-${name}: var(--${name});`);

	const statics: string[] = [];
	for (const [name, factor] of Object.entries(t.radius.scale)) {
		statics.push(`--radius-${name}: calc(var(--radius) * ${factor});`);
	}
	for (const [name, value] of Object.entries(t.spacing)) {
		statics.push(name === "unit" ? `--spacing: ${value};` : `--spacing-${name}: ${value};`);
	}
	statics.push(`--font-sans: ${t.font.sans};`);
	if (t.font.mono) statics.push(`--font-mono: ${t.font.mono};`);
	for (const [name, value] of Object.entries(t.font.size)) {
		statics.push(`--text-${name}: ${value.size};`);
		if (value.lineHeight) statics.push(`--text-${name}--line-height: ${value.lineHeight};`);
	}
	for (const [name, value] of Object.entries(t.motion.duration)) {
		statics.push(`--transition-duration-${name}: ${value};`);
	}
	for (const [name, value] of Object.entries(t.motion.easing)) {
		statics.push(`--ease-${name}: ${value};`);
	}
	if (t.motion.default?.duration) {
		statics.push(`--default-transition-duration: var(--transition-duration-${t.motion.default.duration});`);
	}
	if (t.motion.default?.easing) {
		statics.push(`--default-transition-timing-function: var(--ease-${t.motion.default.easing});`);
	}

	return [
		"/* Generated from design/tokens.json by tools/tokens.ts. Do not edit; edit tokens.json. */\n",
		block(':root,\n[data-theme="light"]', [...themeLines("light"), "color-scheme: light;"]),
		block('[data-theme="dark"]', [...themeLines("dark"), "color-scheme: dark;"]),
		block(":root", [`--radius: ${t.radius.base};`]),
		block("@theme inline", inline),
		block("@theme static", statics),
	].join("\n");
}
