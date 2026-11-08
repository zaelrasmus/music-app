<script lang="ts">
    import { onMount, untrack } from "svelte";

    /**
     * The index's name field (refresh S38b, d), ported from the lab's
     * `NameField`: Rename in place on a card or row, and the New playlist
     * card's field. Focused and selected when it appears, no dialog. Enter
     * saves (an empty name is refused with a word under the field, as the
     * playlist page's rename does), Escape cancels (it stops there, so
     * nothing behind it also takes the key).
     *
     * Leaving the field: a rename saves a valid name and drops an empty one,
     * as the playlist page's does; a new playlist's field keeps its text and
     * stays (a click elsewhere should not make a playlist), and only an
     * empty one closes.
     */
    /** How the field ended: a key (focus goes back to the card) or leaving it (focus is already elsewhere). */
    type Via = "key" | "blur";

    interface Props {
        value?: string;
        label: string;
        placeholder?: string;
        /** Rename: leaving saves. New: leaving keeps the text, unless empty. */
        leave: "save" | "keep";
        /** The name, trimmed and not empty; false keeps the field open. */
        onsave: (name: string, via: Via) => boolean | void;
        oncancel: (via: Via) => void;
        class?: string;
    }

    let { value = "", label, placeholder = "", leave, onsave, oncancel, class: className = "" }: Props = $props();

    /** Starts from the name it replaces; the field owns it from then on. */
    let draft = $state(untrack(() => value));
    let error = $state<string | null>(null);
    let field = $state<HTMLInputElement | null>(null);
    let done = false;

    onMount(() => {
        // The field may ride under the pinned toolbar: no scroll jump on focus.
        field?.focus({ preventScroll: true });
        field?.select();
    });

    function save(via: Via) {
        const name = draft.trim();
        if (name === "") {
            error = "A playlist needs a name.";
            return;
        }
        if (onsave(name, via) === false) return;
        done = true;
    }

    function cancel(via: Via) {
        done = true;
        oncancel(via);
    }
</script>

<span class="name-field-wrap {className}">
    <input
        bind:this={field}
        bind:value={draft}
        class="name-field"
        aria-label={label}
        {placeholder}
        aria-invalid={error !== null}
        oninput={() => (error = null)}
        onclick={(e) => e.stopPropagation()}
        onkeydown={(e) => {
            e.stopPropagation();
            if (e.key === "Enter") {
                e.preventDefault();
                save("key");
            } else if (e.key === "Escape") {
                e.preventDefault();
                cancel("key");
            }
        }}
        onblur={() => {
            if (done) return;
            if (draft.trim() === "") cancel("blur");
            else if (leave === "save") save("blur");
        }}
    />
    {#if error}
        <span class="error" role="alert">{error}</span>
    {/if}
</span>

<style>
    .name-field-wrap {
        display: flex;
        min-width: 0;
        flex-direction: column;
        gap: 2px;
    }

    /* The name's own type, an underline instead of a box: the swap moves nothing. */
    .name-field {
        width: 100%;
        min-width: 0;
        border-radius: 0;
        background: transparent;
        color: var(--foreground);
        font: inherit;
        outline: none;
        box-shadow: inset 0 -1px 0 color-mix(in oklch, var(--foreground) 45%, transparent);
    }

    .name-field::placeholder {
        color: var(--muted-foreground);
    }

    .name-field[aria-invalid="true"] {
        box-shadow: inset 0 -1px 0 var(--destructive);
    }

    .error {
        color: var(--destructive);
        font-size: 12px;
        font-weight: 400;
        line-height: 16px;
    }
</style>
