<script lang="ts">
	import AudioLines from "@lucide/svelte/icons/audio-lines";
	import Disc3 from "@lucide/svelte/icons/disc-3";
	import ListMusic from "@lucide/svelte/icons/list-music";
	import MicVocal from "@lucide/svelte/icons/mic-vocal";
	import X from "@lucide/svelte/icons/x";
	import { untrack, type Component } from "svelte";
	import { coverGradient, coverSeed } from "../../../data/cover";
	import { adaptive } from "../adaptive.svelte";
	import { player } from "../../../data/player.svelte";
	import { fullscreen } from "../../fullscreen/fullscreen.svelte";
	import { reducedMotion } from "../../fullscreen/shared/motion.svelte";
	import DetailsTab from "./DetailsTab.svelte";
	import LyricsTab from "./LyricsTab.svelte";
	import QueueTab from "./QueueTab.svelte";
	import SoundTab from "./SoundTab.svelte";
	import {
		CARD_GAP,
		DURATION,
		LYRICS_TINT,
		MAX_WIDTH,
		MIN_WIDTH,
		rightPanel,
		TAB_LABELS,
		type PanelTab,
	} from "./right-panel.svelte";

	/**
	 * The right panel: one surface, four tabs, resizable from its left edge.
	 *
	 * Rendered as the last children of the box the main view sits in: a spacer
	 * that takes the docked panel's width from the main view, and the panel
	 * itself, always positioned at the box's right edge. Docked, the spacer is
	 * as wide as the panel plus its gaps and the two slide together; floating,
	 * the spacer is 0 and the panel lies over the view with a shadow. A hybrid
	 * switch only changes the spacer, the shadow and the edge, never the open
	 * state, so it does not close and reopen ("no flash"). Only opening and
	 * closing animate.
	 *
	 * Docked, the "Title bar" lab section's Right panel setting decides its
	 * place and look (`rightPanel.place`, S41d; never a line, L9: the sidebar
	 * needs none because its content looks nothing like the view, but the
	 * panel lists the same rows as the view, so it needs some separation):
	 * - In the bar (default): a region of the window, full height and flush
	 *   right like the sidebar on the left, set apart by a 3% tone only, with
	 *   one 8px rounded corner (Windows 11's content pane): square read as
	 *   rigid (L12), 12px as too soft (L13). It runs up into the title bar
	 *   (below);
	 * - Card below: under the title bar, inset `CARD_GAP`, 12px radius, a 4%
	 *   lift.
	 * Floating is always a card with a shadow and a faint edge: it really lies
	 * over the content, and the different shape says so.
	 *
	 * In the bar (docked only): the panel starts at the window's top edge
	 * instead of under the title bar strip, and its header becomes that
	 * strip's height, the tab icons in the bar's row. The header stops short of the title bar's
	 * panel button and the stage's window buttons, which stay on top (the button
	 * then closes the panel, so the header drops its own X). The header's empty
	 * space still drags the window: the stage drags from any non-interactive
	 * target in the top strip. Labels show only when there is room for them,
	 * and the tabs' padding narrows so all four icons fit down to 280px.
	 *
	 * The strip shows `rightPanel.tabs`: three when the lab's "Sound: In
	 * Details" folds Sound into Details (S24c). Keys, sizes and the label
	 * rule all count the visible tabs, so three get the roomier layout back.
	 *
	 * Floating: Escape closes; a click outside does not (it is a companion,
	 * not a menu).
	 */

	interface Props {
		/** The width the main view and a docked panel share, measured by the layout. */
		available: number;
		/** The Queue tab's "See all": opens the Recently played page. */
		onSeeAllHistory?: () => void;
		/** The title bar strip's height (0 when the stage draws its own title bar). */
		titlebarHeight?: number;
	}

	let { available, onSeeAllHistory, titlebarHeight = 0 }: Props = $props();

	/**
	 * What a raised header leaves free on its right: the title bar's panel
	 * button (28px, 144px from the edge in `DesktopApp.svelte`) plus the stage's
	 * window buttons, and a little air.
	 */
	const TITLEBAR_RESERVE = 176;
	/** A tab's icon and the gap between tabs in a raised header, px. */
	const TAB_ICON = 16;
	const RAISED_TAB_GAP = 2;
	/** A tab's side padding: 7px when there is room, never under 3px. */
	const TAB_PAD = 7;
	const TAB_PAD_MIN = 3;
	/** The longest label (about 56px), its margins and a little air. */
	const LABEL_ROOM = 70;

	const tabs = $derived(rightPanel.tabs);
	/**
	 * A raised header shows the selected tab's label only from this width: the
	 * visible 30px icon tabs and the longest label beside the reserve (380px
	 * with four tabs, 348px with three).
	 */
	const raisedLabelWidth = $derived(
		TITLEBAR_RESERVE + 8 + tabs.length * (TAB_ICON + 2 * TAB_PAD) + (tabs.length - 1) * RAISED_TAB_GAP + LABEL_ROOM,
	);

	const floating = $derived(rightPanel.floats(available));
	/** A floating panel keeps a margin inside a narrow window. */
	const width = $derived(floating ? Math.max(Math.min(rightPanel.width, available - 2 * CARD_GAP), 0) : rightPanel.width);
	const open = $derived(rightPanel.open);
	/** Floating is always a card; docked follows the place: in the bar a region, below it a card. */
	const card = $derived(floating || rightPanel.place === "card");
	const inset = $derived(card ? CARD_GAP : 0);
	const raised = $derived(!card && titlebarHeight > 0);

	/**
	 * The blurred cover's strength: the lab's quiet tint on Queue, Details and
	 * Sound;
	 * on Lyrics, 40% for Cover, 25% for Mono (grey reads heavier than colour:
	 * at 40% it became a flat grey box), none for the others (Spotlight draws
	 * its own light inside the tab, L15).
	 */
	const MONO_TINT = 25;
	const onLyrics = $derived(rightPanel.tab === "lyrics");
	const coverStrength = $derived(
		!onLyrics
			? rightPanel.quietTint
			: rightPanel.lyricsBackdrop === "cover"
				? LYRICS_TINT
				: rightPanel.lyricsBackdrop === "mono"
					? MONO_TINT
					: 0,
	);
	const monoCover = $derived(onLyrics && rightPanel.lyricsBackdrop === "mono");
	const labels = $derived(!raised || width >= raisedLabelWidth);
	/**
	 * A raised header has only what the reserve leaves (144px at 320 wide, 96px
	 * at 280): the tabs' padding shrinks to share it, so the fourth icon never
	 * slides under the title bar's panel button or the window buttons.
	 */
	const tabPad = $derived.by(() => {
		if (!raised) return TAB_PAD;
		const room = width - TITLEBAR_RESERVE - 8 - tabs.length * TAB_ICON - (tabs.length - 1) * RAISED_TAB_GAP;
		return Math.max(TAB_PAD_MIN, Math.min(TAB_PAD, Math.floor(room / (2 * tabs.length))));
	});

	$effect(() => {
		rightPanel.raisedNow = raised && open;
	});

	$effect(() => {
		rightPanel.floatingNow = floating;
	});

	// Motion: only an open or a close animates; a resize or a hybrid switch is instant.
	const reduced = $derived(reducedMotion.current);
	const ms = $derived(reduced ? 100 : DURATION);
	let moving = $state(false);
	let movingTimer = 0;
	let lastOpen = untrack(() => rightPanel.open);
	$effect(() => {
		if (open === lastOpen) return;
		lastOpen = open;
		moving = true;
		clearTimeout(movingTimer);
		movingTimer = window.setTimeout(() => (moving = false), ms + 40);
	});
	$effect(() => () => clearTimeout(movingTimer));

	const animate = $derived(moving && !rightPanel.resizing);
	const ease = "var(--ease-standard)";

	/**
	 * Docked slides in from beyond the window's edge (past its gap too), so its
	 * gap to the view opens with it; floating slides a little and fades;
	 * reduced motion only fades.
	 */
	const transform = $derived(
		open || reduced ? "none" : floating ? "translateX(16px)" : `translateX(calc(100% + ${inset}px))`,
	);
	const opacity = $derived(open ? 1 : floating || reduced ? 0 : 1);

	// --- Tabs -----------------------------------------------------------------

	const tabButtons: Record<PanelTab, HTMLButtonElement | null> = $state({
		queue: null,
		lyrics: null,
		details: null,
		sound: null,
	});

	/**
	 * The player bar's own icons for Queue and Lyrics, so the button that opened
	 * a tab and the tab look alike. The selected tab shows its label in a pill;
	 * the others are icons with a tooltip.
	 */
	const TAB_ICONS: Record<PanelTab, Component<{ class?: string }>> = {
		queue: ListMusic,
		lyrics: MicVocal,
		details: Disc3,
		sound: AudioLines,
	};

	function tabKey(event: KeyboardEvent) {
		const i = tabs.indexOf(rightPanel.tab);
		let next: PanelTab | null = null;
		if (event.key === "ArrowRight") next = tabs[(i + 1) % tabs.length];
		else if (event.key === "ArrowLeft") next = tabs[(i - 1 + tabs.length) % tabs.length];
		else if (event.key === "Home") next = tabs[0];
		else if (event.key === "End") next = tabs[tabs.length - 1];
		if (!next) return;
		event.preventDefault();
		rightPanel.tab = next;
		tabButtons[next]?.focus();
	}

	// --- Closing --------------------------------------------------------------

	let aside = $state<HTMLElement | null>(null);

	/** Focus inside a panel that goes inert would be lost: hand it to the title bar button. */
	function close() {
		const hadFocus = aside?.contains(document.activeElement) ?? false;
		rightPanel.open = false;
		if (hadFocus) document.getElementById("right-panel-toggle")?.focus();
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key !== "Escape" || !open || !floating || event.defaultPrevented || fullscreen.open) return;
		const target = event.target as Element | null;
		// Menus and dialogs close first; the lab panel is not the app.
		if (target?.closest?.("[role='menu'], [role='dialog'], [data-lab-chrome]")) return;
		event.preventDefault();
		close();
	}

	// --- Resizing (from the panel's left edge) --------------------------------

	let handle = $state<HTMLDivElement | null>(null);

	function startResize(event: PointerEvent) {
		handle?.setPointerCapture(event.pointerId);
		rightPanel.resizing = true;
		event.preventDefault();
	}

	function moveResize(event: PointerEvent) {
		if (!rightPanel.resizing || !aside) return;
		rightPanel.width = aside.getBoundingClientRect().right - event.clientX;
	}

	function endResize(event: PointerEvent) {
		if (!rightPanel.resizing) return;
		handle?.releasePointerCapture(event.pointerId);
		rightPanel.commit();
	}

	/** The edge is on the left: ArrowLeft widens. */
	function keyResize(event: KeyboardEvent) {
		const step = event.shiftKey ? 32 : 8;
		if (event.key === "ArrowLeft") rightPanel.width = rightPanel.width + step;
		else if (event.key === "ArrowRight") rightPanel.width = rightPanel.width - step;
		else if (event.key === "Home") rightPanel.resetWidth();
		else return;
		event.preventDefault();
		rightPanel.commit();
	}
</script>

<svelte:window {onkeydown} />

<!-- Takes the docked panel (and a card's two gaps) out of the main view. -->
<div
	class="shrink-0"
	aria-hidden="true"
	style:width="{open && !floating ? width + 2 * inset : 0}px"
	style:transition={animate && !reduced ? `width ${ms}ms ${ease}` : "none"}
></div>

<aside
	bind:this={aside}
	id="right-panel"
	class="absolute flex flex-col overflow-hidden {card ? 'rounded-xl' : raised ? 'rounded-tl-lg' : 'rounded-tl-lg pt-2'} {floating
		? 'z-30 bg-background shadow-[0_18px_48px_-12px_rgb(0_0_0/0.5)] ring-1 ring-foreground/[0.08]'
		: 'z-10'}"
	style:top="{raised ? -titlebarHeight : inset}px"
	style:right="{inset}px"
	style:bottom="{inset}px"
	style:width="{width}px"
	style:background={floating ? undefined : "var(--window-surface, var(--background))"}
	style:transform
	style:opacity
	style:transition={animate ? `transform ${ms}ms ${ease}, opacity ${ms}ms ${ease}` : "none"}
	aria-label="Side panel"
	aria-hidden={!open}
	inert={!open}
>
	<!--
	  The cover behind the whole panel, blurred past recognition, as the app's
	  lyrics screen draws it (`lyrics-view.svelte`: 90px blur, saturate 150%,
	  bleeding 6rem past the edges), at the lyrics screen's 40% on Lyrics.
	  Queue and Details match the rest of the app: no tint by default, or the
	  lab's darker tint (`quietTint`, up to 10%) to try (L12, L13). The lab's
	  covers are the generated gradients,
	  standing in for artwork. Behind the tabs too, so no edge runs under the
	  header.
	-->
	<!--
	  The tone: a few percent of the foreground over the window's surface. A
	  region's (In the bar) is quieter, since its straight edge only needs to read
	  as a change of area. Before the bar is measured a region pads its top by
	  the card's gap, so the tabs sit at a card's height.
	-->
	<div
		class="pointer-events-none absolute inset-0 {card ? 'bg-foreground/[0.04]' : 'bg-foreground/[0.03]'}"
		aria-hidden="true"
	></div>

	{#if player.track}
		<div
			class="pointer-events-none absolute -inset-24 bg-cover bg-center blur-[90px] transition-opacity duration-slow ease-standard {monoCover
				? 'grayscale'
				: 'saturate-150'}"
			style:background-image={coverGradient(coverSeed(player.track))}
			style:opacity={coverStrength / 100}
			aria-hidden="true"
		></div>
	{/if}

	<!--
	  Adaptive colour, Ambient (S45c): a faint tint of the playing cover's
	  colour over every tab, strongest at the top (`--adaptive-panel-tint`)
	  and half that at the foot; it crossfades with the rest on a song
	  change. Above the quiet tint's blurred cover, which keeps its slider.
	-->
	{#if adaptive.on("panelTint") && player.track}
		<div
			class="pointer-events-none absolute inset-0"
			style:background-image="linear-gradient(to bottom, color-mix(in oklab, var(--adaptive-glow) var(--adaptive-panel-tint), transparent), color-mix(in oklab, var(--adaptive-glow) calc(var(--adaptive-panel-tint) / 2), transparent))"
			aria-hidden="true"
			data-adaptive-tint
		></div>
	{/if}

	<header
		class="relative flex shrink-0 items-center gap-2 {raised ? 'pl-2' : 'h-11 pr-2 pl-3'}"
		style:height={raised ? `${titlebarHeight}px` : undefined}
		style:padding-right={raised ? `${TITLEBAR_RESERVE}px` : undefined}
	>
		<div class="flex min-w-0 flex-1 items-center {raised ? 'gap-0.5' : 'gap-1'}" role="tablist" aria-label="Side panel">
			{#each tabs as tab (tab)}
				{@const selected = rightPanel.tab === tab}
				{@const Icon = TAB_ICONS[tab]}
				<button
					bind:this={tabButtons[tab]}
					type="button"
					role="tab"
					id="right-panel-tab-{tab}"
					aria-selected={selected}
					aria-controls="right-panel-tabpanel"
					tabindex={selected ? 0 : -1}
					aria-label={TAB_LABELS[tab]}
					title={selected ? undefined : TAB_LABELS[tab]}
					class="flex h-7 items-center rounded-full text-[13px] font-medium transition-colors duration-quick ease-standard focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {selected
						? 'bg-foreground/10 text-foreground'
						: 'text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground'}"
					style:padding-inline="{tabPad}px"
					onclick={() => (rightPanel.tab = tab)}
					onkeydown={tabKey}
				>
					<Icon class="size-4 shrink-0" />
					<!-- The label slides open on the selected tab; reduced motion swaps it. -->
					<span
						class="overflow-hidden whitespace-nowrap motion-safe:transition-[max-width,opacity,margin] motion-safe:duration-base motion-safe:ease-standard {selected &&
						labels
							? 'mr-1 ml-1.5 max-w-24 opacity-100'
							: 'max-w-0 opacity-0'}"
						aria-hidden="true">{TAB_LABELS[tab]}</span
					>
				</button>
			{/each}
		</div>
		{#if !raised}
			<button
				type="button"
				class="grid size-7 shrink-0 place-items-center rounded-md text-muted-foreground transition-colors duration-quick ease-standard hover:bg-foreground/10 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
				aria-label="Close the side panel"
				title="Close (Ctrl+Alt+B)"
				onclick={close}
			>
				<X class="size-4" />
			</button>
		{/if}
	</header>

	<div
		id="right-panel-tabpanel"
		role="tabpanel"
		aria-labelledby="right-panel-tab-{rightPanel.tab}"
		class="relative min-h-0 flex-1 overflow-hidden"
	>
		{#if rightPanel.tab === "queue"}
			<QueueTab onSeeAll={onSeeAllHistory} />
		{:else if rightPanel.tab === "lyrics"}
			<LyricsTab />
		{:else if rightPanel.tab === "details"}
			<DetailsTab />
		{:else}
			<SoundTab />
		{/if}
	</div>

	<!--
	  The resize edge: invisible until touched, wider than the line it shows.
	  Double-click or Home: back to 320px. A window splitter, so focusable and
	  keyboard-operable.
	-->
	<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
	<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
	<div
		bind:this={handle}
		role="separator"
		aria-orientation="vertical"
		aria-label="Resize the side panel"
		aria-valuemin={MIN_WIDTH}
		aria-valuemax={MAX_WIDTH}
		aria-valuenow={rightPanel.width}
		tabindex="0"
		class="group/handle absolute inset-y-0 left-0 z-20 w-1.5 cursor-col-resize touch-none focus-visible:outline-none"
		onpointerdown={startResize}
		onpointermove={moveResize}
		onpointerup={endResize}
		onpointercancel={endResize}
		onkeydown={keyResize}
		ondblclick={() => rightPanel.resetWidth()}
	>
		<span
			class="absolute inset-y-0 left-0 w-[2px] bg-foreground opacity-0 transition-opacity duration-quick ease-standard group-hover/handle:opacity-40 group-focus-visible/handle:opacity-70 {rightPanel.resizing
				? 'opacity-70'
				: ''}"
		></span>
	</div>
</aside>
