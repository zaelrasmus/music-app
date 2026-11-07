<script lang="ts">
	/**
	 * A page's name in its docked band (S34e), for the library now and the
	 * playlist, album and artist pages later (S32 decision, L45): "Library ·
	 * 10000 songs", the name then its meta, one line that ends in an ellipsis
	 * before whatever follows it.
	 *
	 * It fills a box the page keeps for it (absolutely, so it takes no room
	 * and nothing moves when it shows), and only fades: no slide, no size
	 * change, so it is never a layout shift. The page decides when it shows
	 * (its big title out of view, nothing covering the box). It is never a
	 * target: pointers pass through to the bar under it, which drags the
	 * window, and it is hidden from assistive tech, which reads the page's
	 * own title.
	 *
	 * A page with a cover (the playlist page, S35b) puts a 20px copy of it
	 * before the name, so the docked band still says which playlist this is
	 * at a glance; it rides in the same line and fades with it. The band
	 * finds it by `data-docked-cover` (the Hint glow is centred on it, S43c),
	 * and the whole line (cover, name, meta: its own box, as wide as what it
	 * shows, the ellipsis included) by `data-docked-name` (Glow source Name,
	 * S44a); that box is an inline block so the band can watch its width.
	 */
	interface Props {
		name: string;
		/** Read after the name, muted ("10000 songs"); nothing when empty. */
		meta?: string;
		/** The page's cover as a CSS background, drawn 20px before the name. */
		cover?: string | null;
		shown: boolean;
	}

	let { name, meta = "", cover = null, shown }: Props = $props();
</script>

<div class="docked-name" class:shown aria-hidden="true">
	<span class="line" data-docked-name
		>{#if cover}<span class="thumb" data-docked-cover style:background={cover}></span>{/if}<span class="name">{name}</span
		>{#if meta}<span class="meta">{` · ${meta}`}</span>{/if}</span
	>
</div>

<style>
	.docked-name {
		position: absolute;
		inset: 0;
		overflow: hidden;
		opacity: 0;
		pointer-events: none;
		font-size: 13px;
		line-height: var(--lib-control, 36px);
		text-overflow: ellipsis;
		white-space: nowrap;
		user-select: none;
		transition: opacity 200ms var(--ease-standard);
	}

	.shown {
		opacity: 1;
	}

	/* As wide as what it shows, never past the box; the ellipsis is its own. */
	.line {
		display: inline-block;
		max-width: 100%;
		overflow: hidden;
		text-overflow: ellipsis;
		vertical-align: top;
	}

	.name {
		font-weight: 600;
	}

	/* On the text's middle; 8px to the name, as the toolbar's gap. */
	.thumb {
		display: inline-block;
		width: 20px;
		height: 20px;
		margin-right: 8px;
		border-radius: 4px;
		vertical-align: middle;
		translate: 0 -1px;
	}

	.meta {
		color: var(--muted-foreground);
	}

	@media (prefers-reduced-motion: reduce) {
		.docked-name {
			transition-duration: 1ms;
		}
	}
</style>
