import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(async () => ({
  plugins: [tailwindcss(), sveltekit()],
  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,

  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`, and the folders the app
      //    never imports from. The watcher does not read .gitignore, and on
      //    Windows registering their tens of thousands of files (lab
      //    screenshots, the Android build, the lab's own node_modules)
      //    blocks the server until the first page load times out.
      ignored: ["**/src-tauri/**", "**/android/**", "**/design/**", "**/prototypes/**"]
    }
  }
}));
