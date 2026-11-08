<script lang="ts">
    import ChoiceMenu from "$components/library/choice-menu.svelte";
    import EllipsisIcon from "@lucide/svelte/icons/ellipsis";

    /**
     * A card's or row's ⋯ (refresh S38b): Rename (in place) and Delete
     * playlist. Delete is at once, as on the playlist page and as the list
     * did before: the core cannot undo it. Pin to sidebar waits for pins in
     * the core (P10). The card or row styles the pill.
     */
    interface Props {
        name: string;
        onrename: () => void;
        ondelete: () => void;
    }

    let { name, onrename, ondelete }: Props = $props();

    const onselect = (value: string) => {
        if (value === "rename") onrename();
        else if (value === "delete") ondelete();
    };

    const groups = [
        { kind: "action" as const, label: "Playlist", options: [{ value: "rename", label: "Rename" }], onselect },
        {
            kind: "action" as const,
            label: "Delete",
            options: [{ value: "delete", label: "Delete playlist", danger: true }],
            onselect,
        },
    ];
</script>

<ChoiceMenu label="More for {name}" {groups} width={184} square>
    {#snippet trigger()}
        <EllipsisIcon class="size-4" />
    {/snippet}
</ChoiceMenu>
