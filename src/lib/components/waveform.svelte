<script lang="ts">
    import { loading } from "#lib/shared/loading.svelte.ts"
    import { uid } from "#lib/shared/uid.ts"
    import { fetch } from "@tauri-apps/plugin-http"
    import { inflate } from "pako"
    import { cn } from "#lib/utils.ts"

    const key = `progress-gradient-${uid()}`

    let ref = null! as HTMLButtonElement

    let {
        src,
        progress = 0,
        class: className,
        onseek,
    }: {
        src: string
        progress?: number
        class?: string
        onseek: (progress: number) => void
    } = $props()

    let waveform = $state<number[]>(new Array(800).fill(0))

    let loadedSrc = $state("")

    let isLoading = $state(false)

    const loaded = $derived(loadedSrc == src)

    $effect(() => {
        if (!isLoading && !loaded && !loading.fetchError) {
            fetchWaveform()
        }
    })

    function fetchWaveform() {
        isLoading = true
        loading.waveformsCount += 1
        const loadingSrc = src
        fetch(src)
            .then((resp) => {
                if (loadingSrc == src) {
                    if (resp.headers.get("content-encoding") == "gzip") {
                        resp.arrayBuffer().then((buff) => {
                            const inflated = inflate(
                                new Uint8Array(buff),
                                {
                                    toText: true,
                                }
                            )
                            waveform = downsample(JSON.parse(inflated))
                        })
                    } else {
                        resp.json().then((json) => {
                            waveform = downsample(json)
                        })
                    }
                    loadedSrc = src
                    loading.waveformsCount -= 1
                    isLoading = false
                } else {
                    console.info("🕜 Ignored stale waveform")
                    loading.waveformsCount -= 1
                    isLoading = false
                }
            })
            .catch((error: Error) => {
                console.error("⚠️ Failed loading waveform", error)
                loading.waveformsCount -= 1
            })
    }

    const POINTS = 256

    function downsample(data: number[]) {
        if (data.length <= POINTS) return data
        const out = new Array(POINTS)
        for (let i = 0; i < POINTS; i++) {
            const start = Math.floor((i * data.length) / POINTS)
            const end = Math.floor(((i + 1) * data.length) / POINTS)
            let peak = 0
            for (let j = start; j < end; j++) peak = Math.max(peak, data[j])
            out[i] = peak
        }
        return out
    }

    function generateWaveformPath(data: number[]) {
        const pathData = []
        const width = 1000 // Total width of the SVG
        const height = 200 // Total height of the SVG
        const midHeight = height / 2
        const step = width / data.length // Horizontal step size for each data point

        // Top half of the waveform
        pathData.push(`M 0 ${midHeight}`)
        data.forEach((value, index) => {
            const x = index * step
            const y = midHeight - value * midHeight // Flip vertically
            pathData.push(`L ${x} ${y}`)
        })

        // Bottom half (mirrored) of the waveform
        for (let i = data.length - 1; i >= 0; i--) {
            const x = i * step
            const y = midHeight + data[i] * midHeight
            pathData.push(`L ${x} ${y}`)
        }

        pathData.push("Z") // Close the path
        return pathData.join(" ")
    }
</script>

<button
    class={cn(className, "focus:outline-hidden cursor-grab")}
    tabindex={-1}
    onclick={(event) => {
        const rect = ref.getBoundingClientRect()
        progress = (event.clientX - rect.left) / rect.width
        onseek(progress)
    }}
    bind:this={ref}
    aria-label="Waveform"
>
    {#if waveform}
        <svg
            class={cn(
                "size-full transition-transform duration-1000",
                !loaded && "scale-y-0"
            )}
            viewBox={`0 0 1000 200`}
            preserveAspectRatio="none"
        >
            <defs>
                <linearGradient id={key} x1="0" y1="0" x2="1" y2="0">
                    <stop
                        offset={`${progress * 100 || 0}%`}
                        stop-color="hsl(var(--primary))"
                    />
                    <stop
                        offset={`${progress * 100 || 0}%`}
                        stop-color="hsl(var(--muted-foreground))"
                    />
                </linearGradient>
            </defs>
            <path d={generateWaveformPath(waveform)} fill={`url(#${key})`} />
        </svg>
    {/if}
</button>
