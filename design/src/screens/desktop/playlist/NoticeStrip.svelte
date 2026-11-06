<script lang="ts">
	import X from "@lucide/svelte/icons/x";
	import { playlistNotice } from "./notice.svelte";

	/**
	 * The notice (`notice.svelte.ts`) as a strip at the bottom of the page,
	 * centred over the list, above the rows: the popover's surface, one line,
	 * the action as a strong link and a close button. A status region, so
	 * a screen reader hears "Removed … from …" without losing its place.
	 */
	const notice = $derived(playlistNotice.current);
</script>

<div class="notice-slot" role="status" aria-live="polite">
	{#if notice}
		{#key notice.key}
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<div class="notice" onpointerenter={() => playlistNotice.hold()} onpointerleave={() => playlistNotice.release()}>
				<span class="min-w-0 flex-1 truncate">{notice.message}</span>
				{#if notice.action}
					<button type="button" class="action" onclick={() => playlistNotice.run()}>{notice.action.label}</button>
				{/if}
				<button type="button" class="close" aria-label="Dismiss" onclick={() => playlistNotice.dismiss()}>
					<X class="size-3.5" />
				</button>
			</div>
		{/key}
	{/if}
</div>

<style>
	.notice-slot {
		position: absolute;
		right: 0;
		bottom: 16px;
		left: 0;
		z-index: 4;
		display: flex;
		justify-content: center;
		pointer-events: none;
	}

	.notice {
		display: flex;
		max-width: min(520px, calc(100% - 64px));
		align-items: center;
		gap: 12px;
		border: 1px solid var(--border);
		border-radius: 10px;
		background: var(--popover);
		padding: 6px 6px 6px 14px;
		color: var(--popover-foreground);
		font-size: 13px;
		box-shadow: 0 8px 24px -8px rgb(0 0 0 / 0.45);
		pointer-events: auto;
		animation: rise 160ms var(--ease-standard);
	}

	.action {
		flex-shrink: 0;
		border-radius: 6px;
		padding: 4px 8px;
		font-weight: 600;
		white-space: nowrap;
		transition: background-color 120ms var(--ease-standard);
	}

	.action:hover,
	.close:hover {
		background: color-mix(in oklch, var(--foreground) 10%, transparent);
	}

	.close {
		display: grid;
		width: 24px;
		height: 24px;
		flex-shrink: 0;
		place-items: center;
		border-radius: 6px;
		color: var(--muted-foreground);
		transition: background-color 120ms var(--ease-standard);
	}

	.action:focus-visible,
	.close:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	@keyframes rise {
		from {
			opacity: 0;
			translate: 0 6px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.notice {
			animation-duration: 1ms;
		}
	}
</style>
