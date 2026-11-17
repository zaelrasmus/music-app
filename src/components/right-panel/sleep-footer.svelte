<script lang="ts">
    import { tick } from "svelte";
    import CheckIcon from "@lucide/svelte/icons/check";
    import MoonIcon from "@lucide/svelte/icons/moon";
    import { rightPanel } from "$lib/right-panel.svelte";
    import { EXTEND_MINUTES, formatCountdown, sleepStore, SLEEP_MINUTES } from "$lib/sleep.svelte";

    /**
     * The Queue tab's fixed footer: the sleep timer, ported from the lab's
     * `QueueTab` (refresh S28a, T30). At the end of a long queue it was out of
     * reach (refresh L30), so the list scrolls above it and it never moves.
     *
     * One quiet line: "Sleep timer" with "Off" on the right at rest; while
     * set, when the music stops ("Stops in 14:56", "Stops after this track",
     * "Stops after the queue", "Fading out…" over the last 30 seconds) with
     * "+5 min" for a clock and "Cancel". The state truncates rather than
     * wrap, so the line keeps its height whatever sits beside it. A click on
     * the line unfolds the choices upward, in the panel's flow, so the list
     * above gives up the room (no popover: the panel already is the place
     * for it). The player bar's moon opens the tab with the choices unfolded
     * (`rightPanel.focusSleepTimer()`).
     */

    type SleepChoice = { key: string; label: string; current: boolean; choose: () => Promise<void> };

    const choices: SleepChoice[] = $derived([
        { key: "off", label: "Off", current: !sleepStore.armed, choose: () => sleepStore.cancel() },
        ...SLEEP_MINUTES.map((minutes) => ({
            key: `m${minutes}`,
            label: `${minutes} minutes`,
            current: sleepStore.remaining !== null && sleepStore.minutes === minutes,
            choose: () => sleepStore.setMinutes(minutes),
        })),
        // Its own choice because it is a different promise: a track can be
        // paused, seeked or skipped, so "however long is left" computed once
        // would stop the music in the middle of something.
        {
            key: "track",
            label: "End of this track",
            current: sleepStore.endOfTrack,
            choose: () => sleepStore.setEndOfTrack(),
        },
        {
            key: "queue",
            label: "End of the queue",
            current: sleepStore.endOfQueue,
            choose: () => sleepStore.setEndOfQueue(),
        },
    ]);

    /**
     * What will happen, short enough to share the line with "+5 min" and
     * "Cancel" in a 280px panel (the end-of choices have only "Cancel").
     */
    const sleepState = $derived(
        sleepStore.fading
            ? "Fading out…"
            : sleepStore.endOfTrack
              ? "Stops after this track"
              : sleepStore.endOfQueue
                ? "Stops after the queue"
                : `Stops in ${formatCountdown(sleepStore.remaining ?? 0)}`,
    );

    let choosing = $state(false);
    let section = $state<HTMLElement | null>(null);
    let toggle = $state<HTMLButtonElement | null>(null);

    async function showChoices() {
        choosing = true;
        await tick();
        // Focus the current choice, so Enter right away keeps what is set.
        const items = section?.querySelectorAll<HTMLElement>("[data-choice]");
        (section?.querySelector<HTMLElement>('[data-choice][aria-pressed="true"]') ?? items?.[0])?.focus();
    }

    function toggleChoices() {
        if (choosing) choosing = false;
        else void showChoices();
    }

    function pick(choice: SleepChoice) {
        void choice.choose();
        choosing = false;
        toggle?.focus();
    }

    /** Up/Down walk the choices, Home/End jump, Escape folds them back onto the line. */
    function choicesKey(event: KeyboardEvent) {
        const items = [...(section?.querySelectorAll<HTMLElement>("[data-choice]") ?? [])];
        const at = items.indexOf(document.activeElement as HTMLElement);
        const next =
            event.key === "ArrowDown"
                ? Math.min(items.length - 1, at + 1)
                : event.key === "ArrowUp"
                  ? Math.max(0, at - 1)
                  : event.key === "Home"
                    ? 0
                    : event.key === "End"
                      ? items.length - 1
                      : null;
        if (next !== null) {
            event.preventDefault();
            items[next]?.focus();
        } else if (event.key === "Escape") {
            // Only the list closes; a floating panel's own Escape waits for the next press.
            event.preventDefault();
            event.stopPropagation();
            choosing = false;
            toggle?.focus();
        }
    }

    // The player bar's moon: the footer is always in view, so the request only unfolds the choices.
    $effect(() => {
        if (!section || !rightPanel.takeSleepRequest()) return;
        void showChoices();
    });
</script>

<section bind:this={section} class="shrink-0 px-2 pt-1 pb-3" aria-label="Sleep timer">
    <!--
      The choices come first in the flow, so they unfold upward from the line
      and the list above gives up the room. Capped and scrolling on a short
      panel, so the line itself never leaves the bottom.
    -->
    <div id="queue-sleep-choices">
        {#if choosing}
            <ul class="sleep-choices pb-1 pl-5" aria-label="Pause playback after">
                {#each choices as choice (choice.key)}
                    <li>
                        <button
                            type="button"
                            data-choice
                            class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-[13px] transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.06] focus-visible:outline-none {choice.current
                                ? 'text-foreground'
                                : 'text-muted-foreground hover:text-foreground'}"
                            aria-pressed={choice.current}
                            onclick={() => pick(choice)}
                            onkeydown={choicesKey}
                        >
                            <span class="flex-1">{choice.label}</span>
                            {#if choice.current}
                                <CheckIcon class="size-3.5 shrink-0" aria-hidden="true" />
                            {/if}
                        </button>
                    </li>
                {/each}
            </ul>
        {/if}
    </div>

    <!-- One line: the toggle (moon, label or state) and, while set, Cancel. -->
    <div class="flex items-center gap-4">
        <button
            bind:this={toggle}
            type="button"
            class="flex min-w-0 flex-1 items-center gap-3 rounded-md px-2 py-1.5 text-left text-[13px] transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.06] focus-visible:outline-none"
            aria-expanded={choosing}
            aria-controls="queue-sleep-choices"
            aria-label={sleepStore.armed ? `Sleep timer: ${sleepState}` : "Sleep timer: off"}
            title={sleepStore.armed ? sleepState : undefined}
            onclick={toggleChoices}
        >
            <MoonIcon class="size-4 shrink-0 {sleepStore.armed ? 'text-foreground' : 'text-muted-foreground'}" />
            {#if sleepStore.armed}
                <span class="min-w-0 flex-1 truncate font-medium tabular-nums">{sleepState}</span>
            {:else}
                <span class="text-muted-foreground flex-1 font-medium">Sleep timer</span>
                <span class="text-muted-foreground text-xs">Off</span>
            {/if}
        </button>
        {#if sleepStore.armed}
            {#if sleepStore.remaining !== null}
                <button type="button" class="quiet-action shrink-0" onclick={() => sleepStore.extend()}>
                    +{EXTEND_MINUTES} min
                </button>
            {/if}
            <button type="button" class="quiet-action mr-2 shrink-0" onclick={() => sleepStore.cancel()}>Cancel</button>
        {/if}
    </div>
</section>

<style>
    .sleep-choices {
        max-height: min(340px, 50vh);
        overflow-y: auto;
    }

    /* The panel's quiet text buttons, as the Queue tab's Clear and See all. */
    .quiet-action {
        font-size: 12px;
        font-weight: 500;
        color: var(--muted-foreground);
        border-radius: 4px;
        cursor: pointer;
        transition: color 150ms ease;
    }

    .quiet-action:hover,
    .quiet-action:focus-visible {
        color: var(--foreground);
    }

    .quiet-action:focus-visible {
        outline: none;
        text-decoration: underline;
        text-underline-offset: 4px;
    }

    @media (prefers-reduced-motion: reduce) {
        .quiet-action {
            transition: none;
        }
    }
</style>
