<script lang="ts">
    import SettingsChoice, { type Choice } from "$components/settings-choice.svelte";
    import SchematicClassic from "$components/player-bar/schematic-classic.svelte";
    import SchematicInline from "$components/player-bar/schematic-inline.svelte";
    import SchematicEdge from "$components/player-bar/schematic-edge.svelte";
    import SchematicSplit from "$components/player-bar/schematic-split.svelte";
    import { playerBar, type PlayerLayout, type PlayerRhythm, type PlayerSize } from "$lib/player-bar.svelte";
    import { extras } from "$lib/extras.svelte";
    import { waveform } from "$lib/waveform.svelte";
    import { player } from "$lib/player.svelte";
    import { reducedMotion } from "$lib/fullscreen/motion.svelte";

    /** Settings → Appearance → Player bar. Everything applies live. */
    const LAYOUTS: Choice<PlayerLayout>[] = [
        {
            id: "classic",
            label: "Classic",
            icon: SchematicClassic,
            description: "The track on the left, play over the seek bar in the middle, the panels and volume on the right.",
        },
        {
            id: "inline",
            label: "Inline",
            icon: SchematicInline,
            description: "One row: play first, the track, a seek bar across the free width, then the panels and volume.",
        },
        {
            id: "edge",
            label: "Edge",
            icon: SchematicEdge,
            description: "The seek is a thin line along the bar's top edge; play left, the track centred, the panels and volume right.",
        },
        {
            id: "split",
            label: "Split",
            icon: SchematicSplit,
            description: "The track in a column on the left; play and the seek bar as one centred group.",
        },
    ];

    const SIZES: Choice<PlayerSize>[] = [
        { id: "compact", label: "Compact", description: "64 px. The cover, buttons, icons and text shrink together." },
        { id: "standard", label: "Standard", description: "78 px, the bar as it has always been." },
        { id: "large", label: "Large", description: "96 px. The cover, buttons, icons and text grow together." },
    ];

    type Seek = "line" | "waveform";

    /** Edge's seek is the bar's top edge, with no height to give a waveform: it always draws the line. */
    const edge = $derived(playerBar.layout === "edge");

    const SEEKS: Choice<Seek>[] = $derived([
        {
            id: "line",
            label: "Line",
            description: edge
                ? "Edge always draws the seek as a line along the bar's top edge."
                : "A plain bar. Nothing is measured.",
        },
        {
            id: "waveform",
            label: "Waveform",
            description:
                "The shape of the track, so a quiet passage or a drop is visible before you reach it. Each local track is decoded once to measure it (under a second) and kept as 400 bytes in the library; streamed tracks are never measured.",
            disabled: edge,
            reason: "Edge's seek is a thin line on the bar's top edge, with no room for a waveform.",
        },
    ]);

    async function chooseSeek(seek: Seek) {
        const on = seek === "waveform";
        await extras.setWaveform(on);
        // Measured only once it is wanted, and the track already playing does
        // not wait for the next one to get its shape.
        await waveform.reload(on ? player.trackId : null);
    }

    const RHYTHMS: Choice<PlayerRhythm>[] = $derived([
        {
            id: "off",
            label: "Off",
            description: reducedMotion.current
                ? "Off while your system asks for reduced motion; your choice comes back when it stops asking."
                : "No bars, and no audio analysis.",
        },
        {
            id: "subtle",
            label: "Subtle",
            description: "Soft spectrum bars rise behind the bar with the music, kept away from its text; they settle on pause.",
            disabled: reducedMotion.current,
            reason: "Your system asks for reduced motion.",
        },
        {
            id: "strong",
            label: "Strong",
            description: "The same bars, about twice as visible.",
            disabled: reducedMotion.current,
            reason: "Your system asks for reduced motion.",
        },
    ]);
</script>

<div class="flex flex-col gap-4">
    <p class="text-[13px] font-medium">Player bar</p>

    <SettingsChoice
        label="Layout"
        choices={LAYOUTS}
        value={playerBar.layout}
        onchoose={(id) => playerBar.setLayout(id)}
    />

    <SettingsChoice
        label="Size"
        choices={SIZES}
        value={playerBar.size}
        onchoose={(id) => playerBar.setSize(id)}
    />

    <SettingsChoice
        label="Seek"
        choices={SEEKS}
        value={extras.waveform && !edge ? "waveform" : "line"}
        onchoose={(id) => void chooseSeek(id)}
    />

    <SettingsChoice
        label="Rhythm"
        choices={RHYTHMS}
        value={reducedMotion.current ? "off" : playerBar.rhythm}
        onchoose={(id) => {
            // Off under reduced motion is not a choice; it keeps the stored one.
            if (!reducedMotion.current) playerBar.setRhythm(id);
        }}
    />
</div>
