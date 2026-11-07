<script lang="ts">
	import { tick, untrack } from "svelte";
	import { coverSeed } from "../../../data/cover";
	import { player } from "../../../data/player.svelte";
	import { tagStore } from "../../../data/tags.svelte";
	import { library, type Track } from "../../../data/tracks";
	import { libraryState, pageLook, sortValue } from "../library/library.svelte";
	import type { Dock } from "../library/PageHeader.svelte";
	import PageFrame from "../library/PageFrame.svelte";
	import TrackRow from "../TrackRow.svelte";
	import AddPicker from "./AddPicker.svelte";
	import { coverTones, type CoverTones } from "./covers.svelte";
	import NoticeStrip from "./NoticeStrip.svelte";
	import { playlistNotice } from "./notice.svelte";
	import { ARTISTS, playlistLook, playlistPages } from "./playlist-page.svelte";
	import PlaylistBackdrop from "./PlaylistBackdrop.svelte";
	import PlaylistHeader from "./PlaylistHeader.svelte";
	import RowMenu from "./RowMenu.svelte";

	/**
	 * A playlist's page (S35), laid out by the library's shared frame and
	 * head (`PageFrame`, `PageHeader`) from the same switches, so the title
	 * scrolls, folds or docks exactly as the library's does and the toolbar
	 * is the same object; see `LibraryView` for the frame's notes. What it
	 * adds is the playlist's own: its head (`PlaylistHeader`), its songs in
	 * their own order, and the ways to change that order and contents.
	 *
	 * Custom order (S35c, the default sort): rows carry their place in the
	 * playlist, which turns into a drag handle under the pointer. Pressing the
	 * handle and moving drags the row: it stays in its place, faint, and a
	 * line shows where it will land; near the list's top or bottom edge the
	 * list scrolls on its own; letting go drops it there, Escape cancels.
	 * Alt+Up and Alt+Down move the focused row one place. While filtering,
	 * a drop lands before the song under the line in the playlist itself
	 * (the hidden ones keep their order around it).
	 *
	 * Other sorts: the numbers and handles go (a row's place on screen is not
	 * its place in the playlist), and a press-and-move on a row, the gesture
	 * someone tries when they want to rearrange, gets a quiet hint in the
	 * notice strip with "Switch to Custom order" instead of doing nothing
	 * (the would-be click is swallowed, so the row does not start playing).
	 *
	 * Rows play into what is displayed, with the playlist as the player's
	 * source (`player.source`, S23), so the sidebar marks it as playing.
	 * Each row's ⋯ is "Remove from playlist", at once, with Undo in the
	 * strip (S35e). An empty playlist says so and offers the way to fill it
	 * (S35g); a deleted one is replaced by a line with Undo (the lab's
	 * sidebar, reading the data, keeps listing it).
	 *
	 * Backdrop (S36a, b, d, S37; the "Playlist page" lab section): T38's
	 * faint Tint, the cover's colour or the blurred cover behind the page's
	 * column (the frame's backdrop layer: never over the sidebar, under the
	 * title bar, which the page reaches up under, S41f; an Always bar's
	 * backdrop covers it there). How far it reaches into the list is the
	 * Fade into list setting (every version kept to compare, S37a):
	 * - Header (the user's reference 2): it scrolls with the header and is
	 *   gone by the toolbar's bottom (masked from 45% of the way down).
	 * - Partway (Spotify): it scrolls with the header and fades out over the
	 *   first 280px from just above the toolbar's bottom, so it is gone ~240px
	 *   into the rows.
	 * - Reference 1 (the user's reference 1, the default, S37b): it scrolls
	 *   with the page, bright behind the header, a darker translucent band at
	 *   the toolbar, the picture back behind the first rows, then gone
	 *   (masked over its last `REACH_FADE` px) at Reach into list below the
	 *   toolbar's bottom: past that the list sits on the page's own surface,
	 *   and scrolled past it the list is plain.
	 * - Whole list (T39a's version, S37a renamed it from Behind list): it
	 *   stays put, the size of the column, and the rows scroll over it.
	 * Tint is the header's only, whatever the fade: it scrolls with the header
	 * and is gone by its bottom (`PlaylistBackdrop`).
	 * Blurred, its shade is reference 1's profile in every fade
	 * (`PlaylistBackdrop`'s `rows`): the picture bright behind the header,
	 * dimmer but plainly there behind the rows, the band between them darker
	 * still (L61); in Whole list the picture is fixed to the column and the
	 * profile rides up with the header until the band docks (`lift`). The
	 * header's text gets its own scrim instead (`PlaylistHeader`'s `scrim`).
	 * The pinned band (docked or not) over a backdrop:
	 * - Whole list: a darker translucent band (the surface at `BAND` over the
	 *   backdrop wherever the band is, so docked it is the picture at the
	 *   bar's height, darkened, never black: L60) that blurs the rows passing
	 *   under it past reading.
	 * - Reference 1: the same darker translucent band at rest, over the
	 *   picture that scrolls with it.
	 * - Header, Partway: clear at rest (the toolbar sits on the backdrop).
	 * In every fade but Whole list the backdrop leaves with the page, so once
	 * the band sticks there is nothing of it left behind the band: over the
	 * last `CAP_RAMP` px before it sticks the band takes its own copy of the
	 * backdrop (`bandCopy`, S37c): the picture as the column's top looks at
	 * rest, or the header's colour gradient or wash drawn into the band
	 * (opaque, clipped to the band), under a translucent dark layer
	 * (`BAND_DARK`), so docked it reads as reference 1's band, the picture
	 * through a darker veil, never a flat colour; the copy is opaque (on the
	 * surface), so rows passing under it never show.
	 * Whole list is kept exactly as T39a left it (`fixed`).
	 * That stuck band (S43b, the Toolbar backdrop switch) is the above only
	 * with Backdrop. Neutral (the default) and Hint keep the band as above at
	 * rest, but over the same last `CAP_RAMP` px take the plain surface
	 * instead of the copy (`bandNeutral`, Whole list too), so stuck it shows
	 * none of the playlist's colour: the window's surface docked in the bar,
	 * the page's under it with the Toolbar tone over it (S43a). Hint adds the
	 * glow of the cover's dominant colour, lifted to read as light (`tones.light`) behind
	 * the docked cover or the docked name's whole line (Glow source, S44a), and
	 * optionally a second spot behind Play or the right-hand group in the
	 * cover's second colour (`tones.light2`, Second spot, S44b) (`PageHeader`'s
	 * `glow`, S43c).
	 * Over a backdrop the page's muted text is the foreground at 78% rather
	 * than the theme's grey: the grey needs a near-black background for
	 * 4.5:1, which would erase the backdrop; at 78% it holds 4.5:1 over a
	 * grey up to ~90, the level the shade brings each cover to (S36c,
	 * measured in T39).
	 */
	interface Props {
		id: number;
		/** The custom title bar's height, px (0 when the stage draws its own title bar, or none). */
		titlebarHeight?: number;
		/** Docking: what the toolbar keeps clear at its right end, px. */
		toolbarEnd?: number;
	}

	let { id, titlebarHeight = 0, toolbarEnd = 32 }: Props = $props();

	const page = $derived(playlistPages.get(id)!);

	let scroller = $state<HTMLElement | null>(null);
	let list = $state<HTMLElement | null>(null);
	let collapsed = $state(false);
	let pinHeight = $state(0);
	let titleHeight = $state(0);
	/** Fold, Fixed: the head's height (above the scroller). */
	let headHeight = $state(0);
	/** The column's height and width (the scroller's, its gutter included), for the band's copy of the backdrop. */
	let columnHeight = $state(0);
	let columnWidth = $state(0);
	/** Scroll: the band's top in the column, px (where it is at rest, scrolled up to 0 once stuck). */
	let bandTop = $state(0);
	/** Header, Partway: how far the band has taken on the backdrop, 0 at rest to 1 once stuck. */
	let capped = $state(0);

	/** Whole list, Reference 1: the band's own fill over the backdrop, % of the surface (S36b, d). */
	const BAND = 70;
	/** The band's copy of the backdrop: the dark layer over it, % of the surface, per backdrop (S37c). */
	const BAND_DARK = { blur: 55, colour: 40, tint: 30 } as const;
	/** Reference 1: the px over which it fades out, ending at Reach into list. */
	const REACH_FADE = 160;
	/** The band takes on the backdrop over this many px before it sticks. */
	const CAP_RAMP = 48;
	/** The scroller's gutter (`PageFrame`): the band's copy reaches under it, as the backdrop does. */
	const GUTTER = 10;

	/** The toolbar docks in the title bar row as the list scrolls (S32, S41c). */
	const docking = $derived(pageLook.toolbarOnScroll === "bar" && titlebarHeight > 0);
	/** How far the view reaches up under the title bar, px: the whole bar, in every setting (S41f). */
	const reach = $derived(titlebarHeight);
	const mode = $derived(docking ? "scroll" : pageLook.titleMode);
	/** Scroll: the pinned block, and under the bar the bar over it. */
	const pin = $derived(mode === "scroll" ? pinHeight + (docking ? 0 : titlebarHeight) : 0);
	const dock = $derived<Dock | null>(
		titlebarHeight > 0 ? { bar: titlebarHeight, end: toolbarEnd, toolbar: pageLook.toolbarOnScroll } : null,
	);

	const results = $derived(page.results);
	const ids = $derived(results.map((t) => t.id));
	/** Each song's place in the playlist, 1-based (the row number in Custom order). */
	const positions = $derived(new Map(page.trackIds.map((trackId, i) => [trackId, i + 1])));
	const context = $derived({ name: page.name, source: { kind: "playlist" as const, id: page.id } });

	const tones = $derived(playlistLook.backdrop === "off" ? undefined : coverTones(page.coverSeed));
	const backdropKind = $derived(playlistLook.backdrop === "off" ? ("blur" as const) : playlistLook.backdrop);
	const fade = $derived(playlistLook.fade);
	/** Whole list (T39a's path, kept as it was): the backdrop stays put behind the column. Tint never does. */
	const fixed = $derived(fade === "list" && backdropKind !== "tint");
	/** Where the header's toolbar ends at rest, px from the column's top. */
	const headEnd = $derived(mode === "scroll" ? titleHeight + pinHeight : headHeight);
	const reachEnd = $derived(headEnd + playlistLook.reach);
	const mask = $derived(
		backdropKind === "tint"
			? null
			: fade === "header"
				? `linear-gradient(to bottom, #000 ${Math.round(headEnd * 0.45)}px, transparent ${headEnd}px)`
				: fade === "partway"
					? `linear-gradient(to bottom, #000 ${headEnd - 40}px, transparent ${headEnd + 240}px)`
					: fade === "ref1"
						? `linear-gradient(to bottom, #000 ${reachEnd - REACH_FADE}px, transparent ${reachEnd}px)`
						: null,
	);
	/** Every fade but Whole list, in Scroll: the backdrop moves with the list (Fold and Fixed keep the head above it). */
	const backdropScrolls = $derived(mode === "scroll" && !fixed);
	/** Blurred: the header's picture is bright, so its text gets a scrim of its own. */
	const scrim = $derived(!!tones && backdropKind === "blur");
	/** Toolbar backdrop (S43b): the stuck band keeps the backdrop's copy (Backdrop), or takes the plain surface (Neutral, Hint). */
	const bandKeeps = $derived(playlistLook.toolbarBackdrop === "backdrop");
	/** Hint: the glow's colour behind the docked cover or name, the cover's dominant colour as a light (S43c, S44a); the second spot's, its second colour (S44b). */
	const glow = $derived(
		tones && playlistLook.toolbarBackdrop === "hint"
			? {
					colour: tones.light,
					strength: playlistLook.glowStrength,
					reach: playlistLook.glowReach,
					source: playlistLook.glowSource,
					spot:
						playlistLook.glowSpot === "off"
							? null
							: { at: playlistLook.glowSpot, colour: tones.light2, strength: playlistLook.spotStrength },
				}
			: null,
	);
	/** The plain surface the band takes as it sticks: the window's docked in the bar, the page's under it (the band's own). */
	const neutralSurface = $derived(docking ? "var(--window-surface, var(--background))" : "var(--background)");
	/** Whole list, Reference 1: the darker translucent band at the toolbar (reference 1); Header, Partway: clear. */
	const bandDark = $derived(fixed || (fade === "ref1" && backdropKind !== "tint"));
	const bandFill = $derived(
		!tones ? null : bandDark ? `color-mix(in srgb, var(--background) ${BAND}%, transparent)` : "transparent",
	);
	/**
	 * The band's copy of the backdrop (S37c). Blurred: the column's top as it
	 * looks at rest (the picture under the title bar, lighter, then the
	 * header's level). Colour, Tint: the header's gradient or wash drawn into
	 * the band's height, so it reads as the gradient, not as one colour (over
	 * the column, ~70px of it barely changes).
	 */
	const copy = $derived({
		headEnd: backdropKind === "blur" ? headEnd : Math.max(pinHeight, 1),
		rows: backdropKind === "blur" ? { band: mode === "scroll" ? titleHeight : headEnd, top: headEnd } : null,
	});

	// A notice belongs to the page it was shown on.
	$effect(() => {
		void id;
		untrack(() => playlistNotice.dismiss());
	});

	function onscroll() {
		if (!scroller) return;
		// Under the bar, the band sticks at the bar's foot, `under` px sooner.
		const under = mode === "scroll" && !docking ? titlebarHeight : 0;
		capped = Math.min(1, Math.max(0, (scroller.scrollTop - (titleHeight - under - CAP_RAMP)) / CAP_RAMP));
		bandTop = Math.max(under, titleHeight - scroller.scrollTop);
		if (mode !== "fold") {
			collapsed = false;
			return;
		}
		const top = scroller.scrollTop;
		if (collapsed) collapsed = top > 24;
		else collapsed = top > 24 && scroller.scrollHeight - scroller.clientHeight > 140;
	}

	$effect(() => {
		void mode;
		void titleHeight;
		untrack(onscroll);
	});

	$effect(() => {
		const node = scroller;
		if (!node) return;
		const observer = new ResizeObserver(() => {
			columnHeight = node.clientHeight;
			columnWidth = node.offsetWidth;
		});
		observer.observe(node);
		return () => observer.disconnect();
	});

	function play() {
		if (ids.length > 0) player.playQueue(ids, 0, page.name, context.source);
	}

	function shuffle() {
		if (ids.length === 0) return;
		if (!player.shuffle) player.toggleShuffle();
		player.playQueue(ids, Math.floor(Math.random() * ids.length), page.name, context.source);
	}

	function tagsOf(trackId: number) {
		return libraryState.showTags ? tagStore.forTrack(trackId) : [];
	}

	function detailOf(track: Track) {
		return libraryState.showDetail && page.sort !== "custom" ? sortValue(track, page.sort) : null;
	}

	function remove(track: Track) {
		page.remove(track.id);
		playlistNotice.show({
			message: `Removed “${track.title}” from ${page.name}`,
			action: { label: "Undo", run: () => page.undoRemove() },
		});
	}

	// --- Custom order: dragging -------------------------------------------------

	/** The row in hand, the song it will land before (null: the end), and the drop line's y in the list, px. */
	let drag = $state<{ id: number; before: number | null; line: number; y: number } | null>(null);
	let frame = 0;

	/** Where a pointer at `y` would drop: before the first row whose middle is below it. */
	function targetAt(y: number): { before: number | null; line: number } {
		const rows = list ? [...list.querySelectorAll<HTMLElement>("[data-row]")] : [];
		const top = list?.getBoundingClientRect().top ?? 0;
		for (const row of rows) {
			const r = row.getBoundingClientRect();
			if (y < r.top + r.height / 2) return { before: Number(row.dataset.id), line: r.top - top };
		}
		const last = rows.at(-1)?.getBoundingClientRect();
		return { before: null, line: last ? last.bottom - top : 0 };
	}

	/** A drop where the row already is changes nothing: no line for it. */
	const dropLine = $derived.by(() => {
		if (!drag) return null;
		const at = ids.indexOf(drag.id);
		const before = drag.before === null ? ids.length : ids.indexOf(drag.before);
		return before === at || before === at + 1 ? null : drag.line;
	});

	function startDrag(event: PointerEvent, trackId: number) {
		if (event.button !== 0 || !page.custom) return;
		event.preventDefault();
		drag = { id: trackId, ...targetAt(event.clientY), y: event.clientY };
		window.addEventListener("pointermove", moveDrag);
		window.addEventListener("pointerup", endDrag);
		window.addEventListener("pointercancel", cancelDrag);
		window.addEventListener("keydown", escDrag, true);
		frame = requestAnimationFrame(edgeScroll);
	}

	function moveDrag(event: PointerEvent) {
		if (!drag) return;
		drag = { ...drag, ...targetAt(event.clientY), y: event.clientY };
	}

	/** Near the list's edges (under the pinned toolbar at the top), the list scrolls by itself. */
	function edgeScroll() {
		if (!drag || !scroller) return;
		const r = scroller.getBoundingClientRect();
		const top = r.top + (docking ? reach : 0) + pin;
		const step = drag.y < top + 40 ? -10 : drag.y > r.bottom - 40 ? 10 : 0;
		if (step !== 0) {
			scroller.scrollTop += step;
			drag = { ...drag, ...targetAt(drag.y) };
		}
		frame = requestAnimationFrame(edgeScroll);
	}

	function stopDrag() {
		cancelAnimationFrame(frame);
		window.removeEventListener("pointermove", moveDrag);
		window.removeEventListener("pointerup", endDrag);
		window.removeEventListener("pointercancel", cancelDrag);
		window.removeEventListener("keydown", escDrag, true);
	}

	function endDrag() {
		stopDrag();
		if (drag && dropLine !== null) page.move(drag.id, drag.before);
		drag = null;
	}

	function cancelDrag() {
		stopDrag();
		drag = null;
	}

	function escDrag(event: KeyboardEvent) {
		if (event.key !== "Escape") return;
		event.preventDefault();
		event.stopPropagation();
		cancelDrag();
	}

	/** Alt+Up / Alt+Down on a focused row, Custom order only; focus stays on the moved row. */
	async function onRowKey(event: KeyboardEvent, trackId: number) {
		if (!page.custom || !event.altKey || (event.key !== "ArrowUp" && event.key !== "ArrowDown")) return;
		event.preventDefault();
		page.nudge(trackId, event.key === "ArrowUp" ? -1 : 1);
		await tick();
		list?.querySelector<HTMLElement>(`[data-id="${trackId}"] button`)?.focus();
	}

	// --- Other sorts: a drag attempt gets the hint --------------------------------

	let attempt: { x: number; y: number; hinted: boolean } | null = null;
	let swallowClick = false;

	function onListDown(event: PointerEvent) {
		if (page.custom || event.button !== 0) return;
		attempt = { x: event.clientX, y: event.clientY, hinted: false };
		window.addEventListener("pointermove", onAttemptMove);
		window.addEventListener("pointerup", onAttemptUp, { once: true });
	}

	function onAttemptMove(event: PointerEvent) {
		if (!attempt || attempt.hinted) return;
		if (Math.abs(event.clientY - attempt.y) < 10) return;
		attempt.hinted = true;
		swallowClick = true;
		playlistNotice.show({
			message: "Rows follow the sort here",
			action: { label: "Switch to Custom order", run: () => (page.sort = "custom") },
		});
	}

	function onAttemptUp() {
		window.removeEventListener("pointermove", onAttemptMove);
		attempt = null;
		// The click fires after pointerup; let it be swallowed, then stop.
		setTimeout(() => (swallowClick = false));
	}

	function onListClick(event: MouseEvent) {
		if (!swallowClick) return;
		event.preventDefault();
		event.stopPropagation();
		swallowClick = false;
	}

	function searchSongs(query: string) {
		return library
			.filter((t) => query === "" || t.title.toLowerCase().includes(query) || t.artist.toLowerCase().includes(query))
			.map((t) => ({ id: t.id, title: t.title, subtitle: t.artist, cover: coverSeed(t) }));
	}

	function searchArtists(query: string) {
		return ARTISTS.filter((a) => query === "" || a.toLowerCase().includes(query)).map((a) => ({ id: a, title: a }));
	}
</script>

{#snippet rows()}
	<div class="rows px-5 pb-8" class:dragging-list={drag !== null} class:halo={scrim && fixed}>
		{#if page.trackIds.length === 0}
			<!-- S35g: say so, and the way to fill it. -->
			<div class="flex flex-col items-start gap-1 px-3 py-6">
				<p class="text-sm font-medium">This playlist is empty</p>
				{#if page.kind === "automatic"}
					<p class="text-[13px] text-muted-foreground">It fills itself from artists: add one and their songs join.</p>
					<div class="mt-3">
						<AddPicker
							label="Add artist"
							placeholder="Search artists"
							search={searchArtists}
							added={(a) => page.artists.includes(a)}
							onadd={(a) => page.addArtist(a)}
							note="Their songs in the library join the playlist."
						/>
					</div>
				{:else}
					<p class="text-[13px] text-muted-foreground">Find songs in your library and add them here.</p>
					<div class="mt-3">
						<AddPicker
							label="Add songs"
							placeholder="Search the library"
							search={searchSongs}
							added={(trackId) => page.has(trackId)}
							onadd={(trackId) => page.add(trackId)}
						/>
					</div>
				{/if}
			</div>
		{:else if results.length === 0}
			<div class="flex flex-col items-start gap-1 px-3 py-6">
				<p class="text-sm font-medium">Nothing matches</p>
				<p class="text-[13px] text-muted-foreground">Try a shorter filter, or clear the tag filters.</p>
				<button
					type="button"
					class="page-button mt-3 inline-flex items-center text-[13px] font-medium transition-colors duration-quick ease-standard focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
					onclick={() => {
						page.query = "";
						page.tags.clearTags();
					}}
				>
					Clear filters
				</button>
			</div>
		{:else}
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<!-- svelte-ignore a11y_click_events_have_key_events -->
			<ul bind:this={list} class="relative flex flex-col" onpointerdown={onListDown} onclickcapture={onListClick}>
				{#each results as track, i (track.id)}
					<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
					<li data-row data-id={track.id} onkeydown={(e) => onRowKey(e, track.id)}>
						<TrackRow
							{track}
							queueIds={ids}
							index={i}
							tags={tagsOf(track.id)}
							detail={detailOf(track)}
							number={page.custom ? positions.get(track.id) : undefined}
							onhandle={page.custom ? (e) => startDrag(e, track.id) : undefined}
							dragging={drag?.id === track.id}
							{context}
						>
							{#snippet more()}
								<RowMenu title={track.title} onremove={() => remove(track)} />
							{/snippet}
						</TrackRow>
					</li>
				{/each}
				{#if dropLine !== null}
					<li class="drop-line" style:top="{dropLine}px" aria-hidden="true"></li>
				{/if}
			</ul>
		{/if}
	</div>
{/snippet}

{#snippet head()}
	<div bind:clientHeight={headHeight}>
		<PlaylistHeader {page} {mode} {collapsed} {scrim} onPlay={play} onShuffle={shuffle} {dock} />
	</div>
{/snippet}

{#snippet backdrop()}
	{#if tones}
		<PlaylistBackdrop
			{tones}
			kind={backdropKind}
			{headEnd}
			{mask}
			rows={backdropKind === "blur" ? { band: mode === "scroll" ? titleHeight : headEnd, top: headEnd } : null}
			lift={mode === "scroll" && fixed ? titleHeight - bandTop : 0}
		/>
		<!--
			The band's continuation under the scrollbar's gutter: the band is in the
			scroller, which cannot paint there, so without it a bright stripe of the
			backdrop ran beside the band, at rest and docked. The band's fill and,
			but in Whole list, its copy of the backdrop (anchored right, as wide as
			the column), fading in as the band's does.
		-->
		{#if mode === "scroll"}
			<div
				class="page-gutter"
				style:top="{bandTop}px"
				style:width="{GUTTER}px"
				style:height="{pinHeight}px"
				style:background={bandFill}
			>
				{#if !bandKeeps}
					<div class="band-neutral" style:opacity={capped} style:background={neutralSurface}></div>
				{:else if !fixed}
					<div class="gutter-copy" style:opacity={capped} style:width="{columnWidth}px" style:height="{columnHeight}px">
						{@render bandCopy(tones)}
					</div>
				{/if}
			</div>
		{/if}
	{/if}
{/snippet}

<!-- The backdrop as the column's top looks in Whole list docked, under the band's translucent dark layer (S37c). -->
{#snippet bandCopy(tones: CoverTones)}
	<!-- The surface under it: the pre-blurred cover's outermost pixel is not quite opaque (its blur's edge), ~11px once scaled, and rows showed through it at the band's top. -->
	<div class="band-base"></div>
	<PlaylistBackdrop {tones} kind={backdropKind} headEnd={copy.headEnd} rows={copy.rows} />
	<div class="band-dark" style:background="color-mix(in srgb, var(--background) {BAND_DARK[backdropKind]}%, transparent)"></div>
{/snippet}

<!-- Every fade but Whole list: the band's copy of the backdrop, faded in as the band sticks; Neutral, Hint: the plain surface instead, every fade (S43b). -->
{#snippet bandNeutral()}
	<div class="band-neutral" style:opacity={capped} style:background={neutralSurface}></div>
{/snippet}

{#snippet bandCap()}
	{#if tones}
		<div class="band-cap" style:opacity={capped} style:height="{columnHeight}px" style:right="{-GUTTER}px">
			{@render bandCopy(tones)}
		</div>
	{/if}
{/snippet}

{#snippet notice()}
	<NoticeStrip />
{/snippet}

{#if page.deleted}
	<div class="flex h-full flex-col items-start gap-1 px-8 pt-6">
		<p class="text-sm font-medium">“{page.name}” was deleted</p>
		<p class="text-[13px] text-muted-foreground">Its songs stay in your library. (The lab's sidebar still lists it.)</p>
		<button
			type="button"
			class="mt-3 inline-flex h-7 items-center rounded-lg bg-foreground/[0.08] px-3 text-[13px] font-medium transition-colors duration-quick ease-standard hover:bg-foreground/[0.12] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
			onclick={() => {
				page.deleted = false;
				playlistNotice.dismiss();
			}}
		>
			Undo
		</button>
	</div>
{:else}
	{#key page.id}
		<div class="contents" style:--muted-foreground={tones ? "color-mix(in oklch, var(--foreground) 78%, transparent)" : undefined}>
			<PageFrame
				{reach}
				{pin}
				bind:scroller
				{onscroll}
				head={mode === "scroll" ? undefined : head}
				aside={notice}
				backdrop={tones ? backdrop : undefined}
				{backdropScrolls}
			>
				<div class="content">
					{#if mode === "scroll"}
						<PlaylistHeader
							{page}
							{mode}
							{scrim}
							onPlay={play}
							onShuffle={shuffle}
							{dock}
							{bandFill}
							bandFrost={!!tones && bandDark}
							bandLayer={!tones ? undefined : !bandKeeps ? bandNeutral : fixed ? undefined : bandCap}
							toned={!tones || !bandKeeps}
							{glow}
							bind:pinHeight
							bind:titleHeight
						>
							{@render rows()}
						</PlaylistHeader>
					{:else}
						{@render rows()}
					{/if}
				</div>
			</PageFrame>
		</div>
	{/key}
{/if}

<style>
	/* Only carries the muted text's colour over a backdrop. */
	.contents {
		display: contents;
	}

	/* The band's and the rows' stacking context, over the frame's backdrop. */
	.content {
		position: relative;
		isolation: isolate;
		min-height: 100%;
	}

	.band-cap {
		position: absolute;
		top: 0;
		left: 0;
	}

	.page-gutter {
		position: absolute;
		right: 0;
		overflow: hidden;
	}

	.band-base,
	.band-dark,
	.band-neutral {
		position: absolute;
		inset: 0;
	}

	.band-base {
		background: var(--background);
	}

	.gutter-copy {
		position: absolute;
		top: 0;
		right: 0;
	}

	/*
	 * Behind list over the Blurred cover: the picture stays put, so rows scroll
	 * up over the header's bright part; each line of row text carries a
	 * close halo of the surface (its local scrim, S36c), and the picture
	 * between the words keeps its light.
	 */
	.halo :global([data-row]) {
		text-shadow:
			0 0 2px var(--background),
			0 0 6px var(--background),
			0 0 12px var(--background),
			0 0 20px color-mix(in srgb, var(--background) 70%, transparent);
	}

	/* A row's open menu over the rows after it (they are `isolate`, RowMenu). */
	.rows :global(li:has(.row-menu-open)) {
		position: relative;
		z-index: 2;
	}

	/* The drop line: 2px across the rows' width, centred on the gap between two rows. */
	.drop-line {
		position: absolute;
		right: 12px;
		left: 12px;
		height: 2px;
		margin-top: -1px;
		border-radius: 2px;
		background: var(--foreground);
		pointer-events: none;
	}

	.dragging-list,
	.dragging-list :global(*) {
		cursor: grabbing !important;
		user-select: none;
	}

	/* While dragging, the rows under the pointer do not light up or offer their play overlay: only the line speaks. */
	.dragging-list :global(li[data-row]) {
		pointer-events: none;
	}
</style>
