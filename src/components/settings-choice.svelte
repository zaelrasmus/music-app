<script lang="ts" module>
    import type SunIcon from "@lucide/svelte/icons/sun";

    /**
     * One Appearance row: a label, one chip per choice, and a line saying what
     * the selected choice does.
     *
     * The chips are the look the Theme row has always had, shared so that every
     * row in Appearance reads the same. A disabled choice keeps its place and
     * says why in its tooltip, rather than vanishing and shifting the others.
     */
    export type Choice<T extends string> = {
        id: T;
        label: string;
        icon?: typeof SunIcon;
        /** Quiet text after the label, such as what System resolves to. */
        detail?: string;
        /** What this choice does, shown under the chips while it is selected. */
        description?: string;
        disabled?: boolean;
        /** Why it is disabled. */
        reason?: string;
    };
</script>

<script lang="ts" generics="T extends string">
    type Props = {
        label: string;
        /** Quiet text after the label, such as a shortcut. */
        hint?: string;
        choices: Choice<T>[];
        /** The selected id; one matching no choice (a custom value) selects none. */
        value: T | null;
        onchoose: (id: T) => void;
    };

    let { label, hint, choices, value, onchoose }: Props = $props();

    const selected = $derived(choices.find((choice) => choice.id === value));
</script>

<div class="flex flex-col gap-2" role="group" aria-label={label}>
    <span class="text-muted-foreground text-xs font-medium">
        {label}
        {#if hint}
            <span class="opacity-70">— {hint}</span>
        {/if}
    </span>
    <div class="flex flex-wrap gap-2">
        {#each choices as choice (choice.id)}
            {@const on = choice.id === value}
            <button
                type="button"
                class="flex items-center gap-2 rounded-lg border px-3 py-2 text-[13px] transition-colors
                       disabled:cursor-not-allowed disabled:opacity-50
                       {on
                    ? 'border-primary bg-primary/10 text-foreground font-medium'
                    : 'text-muted-foreground enabled:hover:bg-accent enabled:hover:text-foreground'}"
                aria-pressed={on}
                disabled={choice.disabled}
                title={choice.disabled ? choice.reason : undefined}
                onclick={() => onchoose(choice.id)}
            >
                {#if choice.icon}
                    <choice.icon class="size-4" />
                {/if}
                {choice.label}
                {#if choice.detail}
                    <span class="text-muted-foreground text-xs">{choice.detail}</span>
                {/if}
            </button>
        {/each}
    </div>
    {#if selected?.description}
        <p class="text-muted-foreground text-xs">{selected.description}</p>
    {/if}
</div>
