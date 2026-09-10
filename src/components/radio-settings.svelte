<script lang="ts">
    import SettingsSection from "$components/settings-section.svelte";
    import { radio } from "$lib/radio.svelte";
    import RadioIcon from "@lucide/svelte/icons/radio";

    const on = $derived(radio.enabled);
</script>

<SettingsSection
    icon={RadioIcon}
    title="Keep playing when the queue ends"
    description="When a playlist or album finishes, carry on with music like whatever played last."
>
    <div class="flex flex-col gap-3">
        <div class="flex items-center justify-between gap-4">
            <p class="text-muted-foreground text-[13px] leading-relaxed">
                Only once whatever you put on has actually finished. Nothing is
                added to the queue in the meantime — a playlist plays to the end
                first, and anything you queue yourself still goes before it.
            </p>
            <!--
              The same switch as the gapless and loudness panels: three settings
              that do the same kind of thing should not look like three
              different kinds of control.
            -->
            <button
                type="button"
                role="switch"
                aria-checked={on}
                aria-label="Keep playing when the queue ends"
                class="relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full transition-colors {on
                    ? 'bg-primary'
                    : 'bg-muted-foreground/30'}"
                onclick={() => radio.setEnabled(!on)}
            >
                <span
                    class="bg-background inline-block size-5 rounded-full shadow-sm transition-transform {on
                        ? 'translate-x-[22px]'
                        : 'translate-x-0.5'}"
                ></span>
            </button>
        </div>

        <p class="text-muted-foreground text-[13px] leading-relaxed">
            The suggestions come from the service the last track came from —
            <span class="text-foreground font-medium">YouTube</span>'s mix for that
            video, or
            <span class="text-foreground font-medium">SoundCloud</span>'s related
            tracks. Both are stations built around one song rather than a generic
            "popular right now", so what follows a mashup is other mashups.
        </p>

        <p class="text-muted-foreground text-[13px] leading-relaxed">
            A <span class="text-foreground font-medium">file on this computer</span>
            cannot start one: it has no id on either service. Searching for its title
            to find a stand-in would not fail visibly — it would quietly play a
            station built around some other song — so nothing is added instead.
        </p>

        <p class="text-muted-foreground text-[13px] leading-relaxed">
            The station is found while the last track is still playing and then held
            back, so it starts without a pause. It then replaces the finished
            playlist rather than being mixed into it, and you can skip, queue and
            stop it like anything else.
        </p>

        <p class="text-muted-foreground text-[13px] leading-relaxed">
            Nothing happens while
            <span class="text-foreground font-medium">repeat</span> or
            <span class="text-foreground font-medium">loop</span>
            is on, because neither queue ever ends — and nothing happens when you
            stop the music yourself. Added tracks are saved the way an audition is:
            playable and in history, but not filed in your library unless you keep
            them.
        </p>

        {#if radio.busy}
            <p class="text-muted-foreground text-xs">Finding something to play next…</p>
        {:else if on && radio.seededBy}
            <p class="text-muted-foreground truncate text-xs">
                Ready to carry on with music like “{radio.seededBy}”
            </p>
        {/if}
    </div>
</SettingsSection>
