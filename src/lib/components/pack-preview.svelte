<script lang="ts">
    import * as HoverCard from "#lib/components/ui/hover-card/index.ts"
    import type { PackAsset } from "#lib/splice/types.ts"
    import { openUrl } from "@tauri-apps/plugin-opener"
    const {
        pack,
        side = "right",
        size = 12,
        class: className,
    }: {
        pack: PackAsset | undefined
        side?: "right" | "top" | "bottom" | "left"
        size?: number
        class?: string
    } = $props()

    const name = $derived(pack?.name.split("/").slice(-1)[0])
    const imgSrc = $derived(
        (pack?.files.find((f) => f.asset_file_type_slug == "cover_image") ??
            pack?.files[0])?.url
    )
    const thumbSrc = $derived(imgSrc?.replace("c_limit,w_450", "c_limit,w_128"))

    const packURL = $derived(
        `https://splice.com/sounds/packs/${pack?.permalink_base_url}/${pack?.permalink_slug}`
    )
</script>

{#if pack}
    <HoverCard.Root>
        <HoverCard.Trigger
            class="shrink-0"
            onclick={() => pack && openUrl(packURL)}
        >
            <img
                src={thumbSrc}
                alt={name}
                class={`size-${size} rounded`}
                loading="lazy"
                decoding="async"
                draggable="false"
            />
        </HoverCard.Trigger>
        <HoverCard.Content {side} class="flex flex-col justify-center gap-2">
            <button onclick={() => pack && openUrl(packURL)}>
                <img src={imgSrc} alt={name} class="w-full rounded" />
            </button>
            <p>{name}</p>
        </HoverCard.Content>
    </HoverCard.Root>
{:else}
    <div class={`size-${size} rounded shrink-0 bg-muted`}></div>
{/if}
