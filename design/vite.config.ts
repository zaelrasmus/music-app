import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig, type Plugin } from "vite";
import { compileTokens } from "./tools/tokens.ts";

const root = fileURLToPath(new URL(".", import.meta.url));

/**
 * tokens.json -> src/styles/tokens.generated.css, live.
 *
 * The generated file is imported by src/styles/app.css, inside Tailwind, so
 * its `@theme` blocks become utilities. Rewriting it on every tokens.json
 * change lets Tailwind's own dependency tracking push a CSS hot update: no
 * restart, no full reload. A broken tokens.json keeps the last good CSS and
 * shows Vite's error overlay instead.
 */
function labTokens(): Plugin {
	const source = resolve(root, "tokens.json");
	const target = resolve(root, "src/styles/tokens.generated.css");
	const same = (a: string, b: string) => resolve(a).toLowerCase() === b.toLowerCase();

	const generate = () => {
		const css = compileTokens(JSON.parse(readFileSync(source, "utf8")));
		if (!existsSync(target) || readFileSync(target, "utf8") !== css) writeFileSync(target, css);
	};

	return {
		name: "lab-tokens",
		enforce: "pre",
		buildStart() {
			generate();
		},
		configureServer(server) {
			server.watcher.add(source);
			server.watcher.on("change", (file) => {
				if (!same(file, source)) return;
				try {
					generate();
					server.config.logger.info("tokens.json -> src/styles/tokens.generated.css", { timestamp: true });
				} catch (error) {
					const message = error instanceof Error ? error.message : String(error);
					server.config.logger.error(`tokens.json not applied: ${message}`, { timestamp: true });
					server.ws.send({ type: "error", err: { message: `tokens.json not applied: ${message}`, stack: "" } });
				}
			});
		},
	};
}

export default defineConfig({
	plugins: [labTokens(), tailwindcss(), svelte()],
	clearScreen: false,
	// Headless capture profiles live in .lab-shots; watching them only logs EBUSY.
	server: { watch: { ignored: ["**/.lab-shots/**"] } },
});
