<script lang="ts">
	import { provideLabControls } from "./lab/controls.svelte";
	import { applyLabSettings, settings } from "./lab/settings.svelte";
	import Toolbar from "./lab/Toolbar.svelte";
	import DesktopApp from "./screens/desktop/DesktopApp.svelte";
	import MiniPlayer from "./screens/desktop/MiniPlayer.svelte";
	import PhoneApp from "./screens/phone/PhoneApp.svelte";
	import DesktopStage from "./stages/desktop/DesktopStage.svelte";
	import PhoneStage from "./stages/phone/PhoneStage.svelte";

	provideLabControls();
	applyLabSettings();
</script>

{#snippet miniPlayer()}
	<MiniPlayer />
{/snippet}

{#if settings.stage === "desktop"}
	<DesktopStage extras={[{ id: "mini", title: "Mini player", width: 360, height: 120, content: miniPlayer }]}>
		<DesktopApp />
	</DesktopStage>
{:else if settings.stage === "phone"}
	<PhoneStage>
		<PhoneApp />
	</PhoneStage>
{:else}
	<!-- Bare: the phone app full screen, for opening the lab on a real phone. -->
	<div
		class="fixed inset-0"
		style:--safe-top="env(safe-area-inset-top, 0px)"
		style:--safe-bottom="env(safe-area-inset-bottom, 0px)"
		style:--safe-left="env(safe-area-inset-left, 0px)"
		style:--safe-right="env(safe-area-inset-right, 0px)"
	>
		<PhoneApp />
	</div>
{/if}

<Toolbar />
