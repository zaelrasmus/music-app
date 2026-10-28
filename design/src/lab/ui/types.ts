import type { LucideIcon } from "@lucide/svelte";

/** One choice in a Segmented or Select control. */
export type Option<T extends string = string> = {
	value: T;
	label: string;
	/** Optional lucide icon, e.g. `import Sun from "@lucide/svelte/icons/sun"`. Segmented only. */
	icon?: LucideIcon;
};
