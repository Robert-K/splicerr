import { type ClassValue, clsx } from "clsx"
import { twMerge } from "tailwind-merge"
import type { ChordType } from "./splice/types"

export function cn(...inputs: ClassValue[]) {
    return twMerge(clsx(inputs))
}

export const formatKey = (key: string, chord_type: ChordType | null = null) => {
    return key.toUpperCase() + (chord_type ? ` ${chord_type.substring(0,3)}` : "")
}

export const formatDuration = (millis: number) => {
    if (!millis) return "--"
    if (millis < 9_995) return `${(millis / 1000).toFixed(2)} s`
    if (millis < 59_950) return `${(millis / 1000).toFixed(1)} s`
    const totalSeconds = Math.round(millis / 1000)
    const seconds = totalSeconds % 60
    return `${Math.floor(totalSeconds / 60)}:${seconds < 10 ? "0" : ""}${seconds}`
}
