<script lang="ts">
    import "../app.css"
    import { ModeWatcher } from "mode-watcher"
    import { getCurrentWebview } from "@tauri-apps/api/webview"
    import {
        config,
        isSamplesDirValid,
        loadConfig,
        settingsDialog,
    } from "#lib/shared/config.svelte.ts"
    import { onMount } from "svelte"
    import * as Tooltip from "#lib/components/ui/tooltip/index.ts"

    let { children } = $props()

    const DEFAULT_SCALE = 0.8

    $effect(() => {
        getCurrentWebview().setZoom(config.ui_scale * DEFAULT_SCALE)
    })

    onMount(() =>
        loadConfig().then(() => {
            if (!isSamplesDirValid()) {
                settingsDialog.open = true
            }
        })
    )
</script>

<ModeWatcher />
<Tooltip.Provider>
    {@render children?.()}
</Tooltip.Provider>
