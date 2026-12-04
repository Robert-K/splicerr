<script lang="ts">
    import { cn } from "#lib/utils.ts"
    import { openUrl } from "@tauri-apps/plugin-opener"
    import type { Snippet } from "svelte"

    const {
        to,
        children,
        class: className,
    }: { to: string; children: Snippet<[]>; class?: string } = $props()
</script>

<button class={cn("focus:outline-hidden", className)} onclick={() => openUrl(to)}>
    {@render children?.()}
</button>
