<script lang="ts">
	import X from "@lucide/svelte/icons/x";
	import { tagStore } from "../../../data/tags.svelte";
	import { libraryState } from "./library.svelte";
	import type { TagFilter, TagMatch } from "./tag-filter.svelte";
	import TagChip from "./TagChip.svelte";

	/**
	 * The active tag filters under the toolbar (S29e), only while tags filter:
	 * the closed Tags pill shows a count, this strip says which tags and lets
	 * each go with its ×. Included first, then excluded (marked), Untagged,
	 * the match word once two or more tags are included, then Clear.
	 *
	 * After the app: the strip replaces nothing; the app's header shows tag
	 * filters only inside its tag menu today.
	 *
	 * Whose filter: the library's by default, or a page's own (S35b).
	 */

	interface Props {
		filter?: TagFilter;
	}

	let { filter = libraryState }: Props = $props();

	const words: Record<TagMatch, string> = {
		all: "all of them",
		any: "any of them",
		exact: "exactly these",
	};

	const included = $derived(filter.included.map((id) => tagStore.byId(id)).filter((t) => !!t));
	const excluded = $derived(filter.excluded.map((id) => tagStore.byId(id)).filter((t) => !!t));
</script>

{#if filter.tagFiltering}
	<div class="flex flex-wrap items-center gap-1.5" role="group" aria-label="Tag filters">
		{#each included as tag (tag.id)}
			<TagChip id={tag.id} name={tag.name} color={tag.color} size="md" onremove={() => filter.toggleInclude(tag.id)} />
		{/each}
		{#each excluded as tag (tag.id)}
			<TagChip
				id={tag.id}
				name={tag.name}
				color={tag.color}
				size="md"
				excluded
				onremove={() => filter.toggleExclude(tag.id)}
			/>
		{/each}
		{#if filter.untagged}
			<span class="untagged">
				Untagged
				<button type="button" class="remove" aria-label="Remove filter Untagged" onclick={() => filter.toggleUntagged()}>
					<X class="size-3" />
				</button>
			</span>
		{/if}
		{#if included.length >= 2}
			<span class="px-1 text-xs text-muted-foreground">{words[filter.match]}</span>
		{/if}
		<button type="button" class="clear" onclick={() => filter.clearTags()}>Clear</button>
	</div>
{/if}

<style>
	/* TagChip's md look without a colour: Untagged is not a tag. */
	.untagged {
		display: inline-flex;
		height: 26px;
		align-items: center;
		gap: 5px;
		border-radius: 999px;
		background: color-mix(in oklch, var(--foreground) 6%, transparent);
		padding: 0 6px 0 9px;
		font-size: 12px;
		font-weight: 500;
		white-space: nowrap;
	}

	.remove {
		display: grid;
		width: 16px;
		height: 16px;
		place-items: center;
		border-radius: 999px;
		opacity: 0.6;
		transition: opacity 120ms var(--ease-standard), background-color 120ms var(--ease-standard);
	}

	.remove:hover,
	.remove:focus-visible {
		opacity: 1;
		background: color-mix(in oklch, var(--foreground) 10%, transparent);
		outline: none;
	}

	.clear {
		height: 26px;
		border-radius: 6px;
		padding: 0 6px;
		color: var(--muted-foreground);
		font-size: 12px;
		font-weight: 500;
		transition: color 120ms var(--ease-standard);
	}

	.clear:hover,
	.clear:focus-visible {
		color: var(--foreground);
		outline: none;
		text-decoration: underline;
		text-underline-offset: 3px;
	}
</style>
