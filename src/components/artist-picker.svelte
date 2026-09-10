<script lang="ts">
    import { Button } from "$components/ui/button";
    import { providerSearch } from "$lib/provider-search.svelte";
    import UserIcon from "@lucide/svelte/icons/user";
    import SearchIcon from "@lucide/svelte/icons/search";

    /**
     * Which artist did you mean?
     *
     * YouTube lets several channels co-own one upload, and it then shows the
     * row as "benny blanco and 2 more" — a name belonging to nobody, with no
     * channel behind it to open. There is no single right answer to "whose
     * track is this", so rather than picking one and being quietly wrong, this
     * lays out everyone credited and lets the listener say.
     *
     * Native `<dialog>` for the same reasons `prompt-dialog` uses one: a focus
     * trap, Escape to close, inertness behind it and a top-layer stacking
     * context, none of it worth reimplementing.
     */
    let dialog = $state<HTMLDialogElement | null>(null);

    const choice = $derived(providerSearch.artistChoice);

    $effect(() => {
        if (!dialog) return;

        if (choice && !dialog.open) {
            dialog.showModal();
        } else if (!choice && dialog.open) {
            dialog.close();
        }
    });
</script>

<dialog
    bind:this={dialog}
    class="bg-popover text-popover-foreground m-auto w-[min(26rem,calc(100vw-2rem))] rounded-xl border p-0 shadow-2xl backdrop:bg-black/45 backdrop:backdrop-blur-[2px]"
    onclose={() => providerSearch.closeArtistChoice()}
    oncancel={(e) => {
        // Let the store close it, so the state and the element cannot
        // disagree about whether this is open.
        e.preventDefault();
        providerSearch.closeArtistChoice();
    }}
>
    {#if choice}
        <div class="flex flex-col gap-4 p-5">
            <div class="flex flex-col gap-1">
                <h2 class="text-base font-semibold">Who did you mean?</h2>
                <p class="text-muted-foreground text-sm">
                    <!-- The title rather than the byline: the byline is the
                         thing that was not good enough, and repeating it here
                         would name nobody twice. -->
                    Several artists are credited on “{choice.title}”.
                </p>
            </div>

            {#if choice.loading}
                <!-- Four seconds of a real extraction. Saying what is being
                     waited on beats a bare spinner, because this is the one
                     place in the app where a click buys a subprocess. -->
                <p class="text-muted-foreground py-2 text-sm">
                    Asking YouTube who is on this track…
                </p>
            {:else if choice.error}
                <p class="text-destructive text-sm">{choice.error}</p>
            {:else}
                <ul class="flex flex-col">
                    {#each choice.artists as artist (artist.name)}
                        <li>
                            <button
                                type="button"
                                class="hover:bg-accent flex w-full items-center gap-3 rounded-lg px-2 py-2 text-left transition-colors"
                                onclick={() => providerSearch.goToArtist(artist)}
                            >
                                <span
                                    class="bg-muted text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-full"
                                >
                                    {#if artist.url}
                                        <UserIcon class="size-4" />
                                    {:else}
                                        <SearchIcon class="size-4" />
                                    {/if}
                                </span>
                                <span class="flex min-w-0 flex-col">
                                    <span class="truncate text-sm">{artist.name}</span>
                                    <!--
                                      Said plainly rather than hidden. Only the
                                      channel that owns the upload has a page
                                      reported for it; the guests are names
                                      alone, and several channels can carry the
                                      same artist's name. Searching shows those
                                      and lets the listener pick the right one,
                                      which is a judgement this cannot make.
                                    -->
                                    <span class="text-muted-foreground text-xs">
                                        {artist.url
                                            ? "Open their channel"
                                            : "Search for this artist"}
                                    </span>
                                </span>
                            </button>
                        </li>
                    {/each}
                </ul>
            {/if}

            <div class="flex justify-end">
                <Button
                    type="button"
                    variant="ghost"
                    onclick={() => providerSearch.closeArtistChoice()}
                >
                    Cancel
                </Button>
            </div>
        </div>
    {/if}
</dialog>
