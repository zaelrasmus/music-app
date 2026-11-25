<script lang="ts">
	import "./layout.css";
	import { onMount, untrack } from "svelte";
	import { ModeWatcher } from "mode-watcher";
	import { Toaster } from "$components/ui/sonner/index.js";
	import Titlebar from "$components/titlebar.svelte";
	import AppSidebar from "$components/app-sidebar.svelte";
	import PlayerBar from "$components/player-bar.svelte";
	import RightPanel from "$components/right-panel/right-panel.svelte";
	import PromptDialog from "$components/prompt-dialog.svelte";
	import MetadataDialog from "$components/metadata-dialog.svelte";
	import ArtistPicker from "$components/artist-picker.svelte";
	import FullscreenPlayer from "$components/fullscreen/fullscreen-player.svelte";
	import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
	import { chrome } from "$lib/chrome.svelte";
	import { sidebar } from "$lib/sidebar.svelte";
	import { titlebar } from "$lib/titlebar.svelte";
	import { playerBar } from "$lib/player-bar.svelte";
	import { rightPanel } from "$lib/right-panel.svelte";
	import { playlistLook } from "$lib/playlist-look.svelte";
	import { player } from "$lib/player.svelte";
	import { lyricsStore } from "$lib/lyrics.svelte";
	import { selection } from "$lib/selection.svelte";
	import { nav } from "$lib/nav.svelte";
	import { playlistStore } from "$lib/playlists.svelte";
	import { backForward } from "$lib/back-forward.svelte";
	import { adaptive, useAdaptiveColour } from "$lib/adaptive.svelte";

	const { children } = $props();

	/** The playing cover's colour, published on the document root for the playback places. */
	useAdaptiveColour();

	/**
	 * Lyrics belong to a track, so changing tracks invalidates them.
	 *
	 * Here rather than inside the Lyrics tab because the tab is only mounted
	 * while it is selected: without this, opening it after three skips would
	 * show whatever was found for the track playing when it was last closed.
	 */
	$effect(() => {
		lyricsStore.trackChanged(player.trackId);
	});

	/**
	 * Every place the user lands on, for back and forward.
	 *
	 * Watched here rather than recorded where navigation happens: the open
	 * playlist's id only changes when another one is opened or it is closed,
	 * so its query re-running is not a step, and a view change and an opening
	 * in the same tick arrive as one place.
	 */
	$effect(() => {
		const place = {
			view: nav.view,
			playlist: nav.view === "playlists" ? playlistStore.openId : null,
		};
		untrack(() => backForward.record(place));
	});

	/**
	 * Where the open view lies under the title bar: the row's width less the
	 * sidebar on the left and a docked right panel on the right. The bar drags
	 * the window outside it and lets the pointer through to the view inside it.
	 */
	let rowWidth = $state(0);
	let mainLeft = $state(0);
	let mainWidth = $state(0);
	/** The width the open view and a docked right panel share: the panel's hybrid rule reads it. */
	let contentWidth = $state(0);
	/** Hoisted so the attachment keeps its identity; the sidebar resizing moves the view's box. */
	function watchLeft(node: HTMLElement) {
		const observer = new ResizeObserver(() => (mainLeft = node.offsetLeft));
		observer.observe(node);
		return () => observer.disconnect();
	}
	$effect(() => {
		titlebar.pageLeft = mainLeft;
		titlebar.pageRight = Math.max(0, rowWidth - mainLeft - mainWidth);
	});

	/**
	 * The window is configured `visible: false`, so showing it is this app's
	 * job. Done here rather than in a view because the layout is the last thing
	 * that can fail before something is on screen -- and a window that never
	 * appears is indistinguishable from an app that never started.
	 */
	onMount(() => {
		const chromeReady = chrome.start();
		void sidebar.restore();
		void titlebar.restore();
		void playerBar.restore();
		void rightPanel.restore();
		void playlistLook.restore();
		void adaptive.restore();

		return () => {
			chromeReady.then((stop) => stop());
		};
	});

	/**
	 * Shortcuts.
	 *
	 * Deliberately few, and none of them single letters: this app has text
	 * inputs on every view, and a bare `s` for search would fight every one of
	 * them. Anything typed into a field is left alone.
	 */
	function shortcut(event: KeyboardEvent) {
		// The fullscreen player covers everything here and owns the keyboard
		// while it is open -- including the Escape it has just closed itself on.
		if (fullscreen.open || fullscreen.claimed(event)) return;

		// Before the typing guard: Escape is how you get out of a selection, and
		// it has to work whatever has focus.
		//
		// A floating right panel comes first because it lies over the list a
		// selection was made in; menus, dialogs and the lyrics picker in it
		// close first.
		if (
			event.key === "Escape" &&
			rightPanel.open &&
			rightPanel.floatingNow &&
			!event.defaultPrevented &&
			!(event.target as Element | null)?.closest?.("[role='menu'], [role='dialog']")
		) {
			rightPanel.setOpen(false);
			return;
		}
		// An Escape something already used (the lyrics picker stepping back)
		// is not also a request to drop the selection.
		if (event.key === "Escape" && selection.active && !event.defaultPrevented) {
			selection.clear();
			return;
		}

		const target = event.target as HTMLElement | null;
		const typing =
			target?.tagName === "INPUT" ||
			target?.tagName === "TEXTAREA" ||
			target?.isContentEditable === true;

		// Back and forward work from a field too: Alt+arrows move nothing in one.
		// Not when a focused control already used the arrow (a seek bar, a
		// splitter): one key, one action.
		if (
			!event.defaultPrevented &&
			event.altKey &&
			!event.ctrlKey &&
			!event.shiftKey &&
			(event.key === "ArrowLeft" || event.key === "ArrowRight")
		) {
			event.preventDefault();
			if (event.key === "ArrowLeft") backForward.back();
			else backForward.forward();
			return;
		}

		if (event.ctrlKey && !event.shiftKey && !event.altKey && event.key === "b") {
			event.preventDefault();
			sidebar.toggle();
			return;
		}

		if (event.ctrlKey && !event.shiftKey && !event.altKey && event.key === "q") {
			event.preventDefault();
			rightPanel.toggle("queue");
			return;
		}

		if (event.ctrlKey && !event.shiftKey && !event.altKey && event.key === "l") {
			event.preventDefault();
			rightPanel.toggle("lyrics");
			return;
		}

		if (typing) return;

		// Nudging the lyrics against the audio. Unmodified, because it is a
		// tuning gesture repeated until it looks right, and a modifier makes
		// that tedious — but only while synced lyrics show in the panel, so the
		// keys are free everywhere else.
		if (lyricsStore.open && lyricsStore.synced && (event.key === "[" || event.key === "]")) {
			event.preventDefault();
			void lyricsStore.nudge(event.key === "[" ? 1 : -1);
			return;
		}

		// Space is the one unmodified key worth taking. It is what every player
		// uses, and the check above means it still types a space in a search box.
		if (event.key === " ") {
			event.preventDefault();
			void player.togglePlayPause();
		}
	}

	/** The mouse's side buttons: back (3) and forward (4), as in a browser. */
	function sideButton(event: MouseEvent) {
		if (fullscreen.open || (event.button !== 3 && event.button !== 4)) return;
		event.preventDefault();
		if (event.button === 3) backForward.back();
		else backForward.forward();
	}
</script>

<svelte:window onkeydown={shortcut} onmouseup={sideButton} />

<!-- `track` keeps following the OS until the user pins a mode; the dark class
     goes on <html>, which is what `@custom-variant dark` matches. -->
<ModeWatcher />

<Toaster position="bottom-center" />
<PromptDialog />
<MetadataDialog />
<ArtistPicker />

<!--
  The shell.

  `h-screen` with every region a flex child, so nothing is positioned
  absolutely and nothing needs bottom padding to clear the player bar. The
  window itself never scrolls -- the one scroll container is inside whichever
  view is open.
-->
<div class="relative flex h-screen flex-col overflow-hidden">
	<!-- Inert under the fullscreen player, so Tab and screen readers stay in it. -->
	<div class="flex min-h-0 flex-1 flex-col" inert={fullscreen.open}>
		<Titlebar />

		<!-- Clipped sideways only: every view reaches up under the title bar
		     (`page/page-frame.svelte`), which lies over it. -->
		<div class="flex min-h-0 flex-1 overflow-x-clip" bind:clientWidth={rowWidth}>
			<AppSidebar />

			<!-- The open view and the right panel; a floating panel stays inside
			     this box, and a raised one rises out of it (clipped sideways only). -->
			<div
				class="relative flex min-w-0 flex-1 overflow-x-clip"
				bind:clientWidth={contentWidth}
				{@attach watchLeft}
			>
				<main class="relative min-w-0 flex-1 overflow-x-clip" bind:clientWidth={mainWidth}>
					{@render children()}
				</main>

				<RightPanel available={contentWidth} />
			</div>
		</div>

		<PlayerBar />
	</div>

	<!-- Over the whole window, rail and player bar included. -->
	<FullscreenPlayer />
</div>
