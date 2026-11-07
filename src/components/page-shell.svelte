<script lang="ts" module>
    import { getContext, setContext, type Snippet } from "svelte";

    /**
     * What a head drawn inside the shell's title block hands the shell to pin
     * (`ListHeader`): its toolbar row, what goes under it, and its docked
     * name with the line it waits for. A sticky toolbar has to be a sibling
     * of the rows, so the shell renders them, not the head.
     */
    export type ShellBand = {
        row: Snippet<[Snippet]> | null;
        strip: Snippet | null;
        docked: { name: string; meta: string } | null;
        watch: HTMLElement | null;
    };

    const BAND = Symbol("page-shell-band");

    /** The enclosing shell's band, for a head to fill (none outside a shell). */
    export function shellBand(): ShellBand | undefined {
        return getContext<ShellBand | undefined>(BAND);
    }
</script>

<script lang="ts">
    import PageFrame from "$components/page/page-frame.svelte";
    import PageHeader from "$components/page/page-header.svelte";

    /**
     * The frame every view sits in.
     *
     * One scroller per view, with the head inside it (`page/page-frame.svelte`,
     * `page/page-header.svelte`, refresh S41): the title scrolls away with the
     * list, and the toolbar sticks, under the title bar or docked in it, as
     * Settings → Appearance → Title bar says. The search box, the filters and
     * the actions stay in reach while a thousand-row list moves underneath
     * them; the title is what gives way.
     *
     * One gutter, `px-8`, shared by the header and the list. The demo used a
     * slightly different left edge on each view and on each element within a
     * view; misalignment like that is felt by people who could never name it,
     * so there is exactly one number here and everything hangs off it.
     */
    interface Props {
        /** Replaces the default title block — used for `ListHeader`, which pins its own toolbar. */
        hero?: Snippet;
        title?: string;
        /** A quiet count or state, set beside the title. */
        badge?: string | number | null;
        subtitle?: string;
        /** Sits before the title — a back button, when a view has depth. */
        leading?: Snippet;
        /** Buttons on the title row. */
        actions?: Snippet;
        /** Search boxes and filters — the pinned toolbar, not the list. */
        toolbar?: Snippet;
        children: Snippet;
    }

    let {
        hero,
        title,
        badge = null,
        subtitle,
        leading,
        actions,
        toolbar,
        children,
    }: Props = $props();

    const band = $state<ShellBand>({ row: null, strip: null, docked: null, watch: null });
    setContext(BAND, band);

    let pin = $state(0);
</script>

{#snippet defaultTitle()}
    <div class="flex items-start justify-between gap-4">
        {#if leading}
            <div class="flex shrink-0 items-center pt-1">
                {@render leading()}
            </div>
        {/if}

        <div class="flex min-w-0 flex-1 flex-col gap-1">
            <h1
                class="flex items-baseline gap-2.5 text-[28px] leading-[1.15] font-bold tracking-[-0.02em]"
            >
                {title}
                {#if badge !== null && badge !== ""}
                    <span
                        class="text-muted-foreground text-sm font-normal tracking-normal tabular-nums"
                    >
                        {badge}
                    </span>
                {/if}
            </h1>
            {#if subtitle}
                <p class="text-muted-foreground text-[13px]">{subtitle}</p>
            {/if}
        </div>

        {#if actions}
            <div class="flex shrink-0 items-center gap-2">
                {@render actions()}
            </div>
        {/if}
    </div>
{/snippet}

<!-- The view's own toolbar as the row; it fills it, so no docked name. -->
{#snippet defaultRow()}
    <div class="flex min-w-0 flex-1 flex-col gap-2">
        {@render toolbar?.()}
    </div>
{/snippet}

<PageFrame {pin}>
    <PageHeader
        title={hero ?? defaultTitle}
        row={hero ? (band.row ?? undefined) : toolbar ? defaultRow : undefined}
        strip={hero ? (band.strip ?? undefined) : undefined}
        docked={hero ? band.docked : null}
        watch={hero ? band.watch : null}
        bind:pinHeight={pin}
    >
        <!-- Rows are indented one step less than the header, so a row's hover
             background bleeds slightly wider than the heading above it and the
             list reads as a surface rather than as a stack of paragraphs. -->
        <div class="px-5 pb-8">
            {@render children()}
        </div>
    </PageHeader>
</PageFrame>
