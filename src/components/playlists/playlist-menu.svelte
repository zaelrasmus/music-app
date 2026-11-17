<script lang="ts">
    import ChoiceMenu from "$components/library/choice-menu.svelte";
    import EllipsisIcon from "@lucide/svelte/icons/ellipsis";

    /**
     * A card's or row's ⋯ (refresh S38b): Rename (in place), Pin to sidebar /
     * Unpin and Delete playlist. Delete has Undo, as on the playlist page:
     * the card goes at once, the delete runs when the notice closes. The card
     * or row styles the pill.
     */
    interface Props {
        name: string;
        pinned: boolean;
        onrename: () => void;
        onpin: () => void;
        ondelete: () => void;
    }

    let { name, pinned, onrename, onpin, ondelete }: Props = $props();

    const onselect = (value: string) => {
        if (value === "rename") onrename();
        else if (value === "pin") onpin();
        else if (value === "delete") ondelete();
    };

    const groups = $derived([
        {
            kind: "action" as const,
            label: "Playlist",
            options: [
                { value: "rename", label: "Rename" },
                { value: "pin", label: pinned ? "Unpin from sidebar" : "Pin to sidebar" },
            ],
            onselect,
        },
        {
            kind: "action" as const,
            label: "Delete",
            options: [{ value: "delete", label: "Delete playlist", danger: true }],
            onselect,
        },
    ]);
</script>

<ChoiceMenu label="More for {name}" {groups} width={184} square>
    {#snippet trigger()}
        <EllipsisIcon class="size-4" />
    {/snippet}
</ChoiceMenu>
