import { defineConfig } from "vite"
import { sveltekit } from "@sveltejs/kit/vite"
import tailwindcss from "@tailwindcss/vite"
import adapter from "@sveltejs/adapter-static"
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte"

const host = process.env.TAURI_DEV_HOST

export default defineConfig({
    plugins: [
        tailwindcss(),
        sveltekit({
            preprocess: vitePreprocess(),
            // Tauri has no Node.js server, so the app is prerendered
            adapter: adapter(),
        }),
    ],
    clearScreen: false,
    server: {
        port: 1337,
        strictPort: true,
        host: host || false,
        hmr: host
            ? {
                  protocol: "ws",
                  host,
                  port: 1338,
              }
            : undefined,
        watch: {
            ignored: ["**/src-tauri/**"],
        },
    },
})
