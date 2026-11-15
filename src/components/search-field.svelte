<script lang="ts">
    import LoaderIcon from "@lucide/svelte/icons/loader-circle";
    import SearchIcon from "@lucide/svelte/icons/search";
    import XIcon from "@lucide/svelte/icons/x";

    /**
     * The Search page's field, the header's hero (refresh S40b, i), ported
     * from the lab's `SearchHeader`: up to 36rem wide and a step taller than
     * the toolbar's other controls (their height and 8px), in their Filled
     * look (`--lib-*`, from the page frame).
     *
     * One slot at its end holds the spinner while a search is pending or in
     * flight, else the clear button once there is text: they swap in place,
     * so typing, searching or clearing never moves or resizes anything.
     *
     * Enter runs now (no debounce); Escape clears. `Ctrl+F` anywhere and `/`
     * outside a field focus it, text selected; focused on mount while nothing
     * else holds focus (`autofocus`).
     */
    interface Props {
        value: string;
        /** The field's name and placeholder: "Search YT Music". */
        label: string;
        busy?: boolean;
        oninput: (value: string) => void;
        onenter?: () => void;
        autofocus?: boolean;
    }

    let { value, label, busy = false, oninput, onenter, autofocus = true }: Props = $props();

    let field = $state<HTMLInputElement | null>(null);

    function focusField() {
        // The field rides in the sticky band: a plain focus() would scroll the list to its place in the flow.
        field?.focus({ preventScroll: true });
        field?.select();
    }

    /**
     * Focused on open (S40b), and again when the field is made anew while
     * nothing else holds focus: the head may lay out once before the title
     * bar is measured and rebuild its row in the docking branch.
     */
    $effect(() => {
        const el = field;
        if (!el || !autofocus) return;
        const active = document.activeElement;
        if (!active || active === document.body) el.focus({ preventScroll: true });
    });

    $effect(() => {
        const onkeydown = (event: KeyboardEvent) => {
            if (event.defaultPrevented) return;
            const ctrlF =
                (event.ctrlKey || event.metaKey) &&
                !event.altKey &&
                !event.shiftKey &&
                event.key.toLowerCase() === "f";
            const slash = event.key === "/" && !event.ctrlKey && !event.metaKey && !event.altKey;
            if (!ctrlF && !slash) return;
            if (slash && (event.target as HTMLElement | null)?.closest("input, textarea, select, [contenteditable]")) return;
            event.preventDefault();
            focusField();
        };
        window.addEventListener("keydown", onkeydown);
        return () => window.removeEventListener("keydown", onkeydown);
    });
</script>

<div class="query">
    <SearchIcon class="query-icon" />
    <input
        bind:this={field}
        {value}
        type="search"
        placeholder={label}
        aria-label={label}
        aria-keyshortcuts="Control+F /"
        title="{label} (Ctrl+F or /)"
        autocomplete="off"
        spellcheck="false"
        oninput={(e) => oninput(e.currentTarget.value)}
        onkeydown={(e) => {
            if (e.key === "Enter") {
                e.preventDefault();
                onenter?.();
            } else if (e.key === "Escape" && value !== "") {
                // Clears rather than blurring: the field is what stands between the user and the start again.
                e.preventDefault();
                e.stopPropagation();
                oninput("");
            }
        }}
    />
    {#if busy}
        <span class="end-icon" role="status" aria-label="Searching"><LoaderIcon class="spinner" /></span>
    {:else if value !== ""}
        <button
            type="button"
            class="end-icon clear"
            aria-label="Clear search"
            onclick={() => {
                oninput("");
                focusField();
            }}
        >
            <XIcon class="clear-icon" />
        </button>
    {/if}
</div>

<style>
    .query {
        --query-height: calc(var(--lib-control, 28px) + 8px);
        position: relative;
        display: flex;
        min-width: 12rem;
        max-width: 36rem;
        flex: 1 1 36rem;
        align-items: center;
    }

    .query :global(.query-icon) {
        position: absolute;
        left: 12px;
        width: 18px;
        height: 18px;
        color: var(--muted-foreground);
        pointer-events: none;
    }

    input {
        width: 100%;
        height: var(--query-height);
        border: 1px solid var(--lib-border, var(--border));
        border-radius: var(--lib-radius, 8px);
        background: var(--lib-fill, transparent);
        padding: 0 calc(var(--query-height) + 2px) 0 40px;
        color: var(--foreground);
        font-size: 15px;
        outline: none;
        transition:
            background-color 120ms var(--ease-standard),
            box-shadow 120ms var(--ease-standard);
    }

    input::placeholder {
        color: var(--muted-foreground);
    }

    /* The browser's own clear button: this field has its own. */
    input::-webkit-search-cancel-button {
        display: none;
    }

    input:hover {
        background: var(--lib-fill-hover, var(--accent));
    }

    /* As the library's filled field: the deeper fill and a 1px inset line, no heavy ring. */
    input:focus {
        background: var(--lib-fill-open, var(--accent));
        box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--foreground) 22%, transparent);
    }

    .end-icon {
        position: absolute;
        right: calc((var(--query-height) - 24px) / 2);
        display: grid;
        width: 24px;
        height: 24px;
        place-items: center;
        border-radius: 999px;
        color: var(--muted-foreground);
    }

    .clear:hover {
        background: var(--accent);
        color: var(--foreground);
    }

    .clear:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }

    .end-icon :global(.clear-icon) {
        width: 14px;
        height: 14px;
    }

    .end-icon :global(.spinner) {
        width: 16px;
        height: 16px;
        animation: spin 900ms linear infinite;
    }

    @keyframes spin {
        to {
            rotate: 360deg;
        }
    }

    @media (prefers-reduced-motion: reduce) {
        .end-icon :global(.spinner) {
            animation-duration: 2400ms;
        }
    }
</style>
