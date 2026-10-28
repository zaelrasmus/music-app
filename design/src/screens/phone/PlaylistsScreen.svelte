<script lang="ts">
	import CloudDownload from "@lucide/svelte/icons/cloud-download";
	import Download from "@lucide/svelte/icons/download";
	import Plus from "@lucide/svelte/icons/plus";
	import { songs } from "../../data/format";
	import { playlists } from "../../data/playlists";
	import CoverArt from "../shared/CoverArt.svelte";
	import ListRow from "./ListRow.svelte";

	/**
	 * The playlists tab (`PlaylistsScreen.kt`): sort, Import, Downloads and
	 * New on one row, then a row per playlist. Opening one is not built.
	 */

	const icon =
		"grid size-12 shrink-0 place-items-center rounded-full text-muted-foreground transition-colors duration-quick ease-standard active:bg-foreground/10";
</script>

<div class="sticky top-0 z-[1] bg-background" style:padding-top="var(--safe-top, 0px)">
	<div class="flex items-center pt-1 pr-1 pl-2">
		<button
			type="button"
			class="h-10 rounded-full px-3 text-sm font-medium text-primary transition-colors duration-quick ease-standard active:bg-foreground/10"
		>
			Default
		</button>
		<span class="flex-1"></span>
		<button type="button" class={icon} aria-label="Import a playlist"><CloudDownload class="size-5" /></button>
		<button type="button" class={icon} aria-label="Downloads"><Download class="size-5" /></button>
		<button type="button" class={icon} aria-label="New playlist"><Plus class="size-5" /></button>
	</div>
</div>

{#each playlists as playlist (playlist.id)}
	<ListRow title={playlist.name} subtitle={songs(playlist.trackIds.length)} onclick={() => {}}>
		{#snippet leading()}
			<CoverArt seed={playlist.name} class="size-12 rounded-sm" />
		{/snippet}
	</ListRow>
{/each}
