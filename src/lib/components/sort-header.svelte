<script lang="ts">
    import { cn } from "#lib/utils.ts"
    import ChevronDown from "@lucide/svelte/icons/chevron-down"
    import ChevronsUpDown from "@lucide/svelte/icons/chevrons-up-down"
    import Button, {
        type ButtonProps,
    } from "#lib/components/ui/button/button.svelte"
    import type { AssetSortType, SortOrder } from "#lib/splice/types.ts"

    let {
        class: className,
        value,
        label,
        sort,
        order,
        onsort,
    }: {
        class?: string
        value: AssetSortType
        label: string
        sort: AssetSortType
        order: SortOrder
        onsort: (newSort: AssetSortType) => void
    } = $props()

    const active = $derived(value == sort)
</script>

<div class={className}>
    <Button
        variant="ghost"
        size="sm"
        class={cn(
            "gap-0 p-1",
            active ? "text-primary" : "text-muted-foreground"
        )}
        onclick={() => onsort(value)}
    >
        <p>{label}</p>
        {#if active}
            <ChevronDown
                size="18"
                class={cn(
                    "transition-transform ease-in-out",
                    order == "ASC" ? "-rotate-180" : ""
                )}
            />
        {:else}
            <ChevronsUpDown size="12" />
        {/if}
    </Button>
</div>
