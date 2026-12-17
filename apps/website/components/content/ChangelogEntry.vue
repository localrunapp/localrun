<template>
    <div class="relative pl-8 pb-8 border-l-2 border-gray-200 dark:border-gray-700 last:border-l-0 last:pb-0">
        <!-- Timeline Dot -->
        <div
            class="absolute -left-[9px] top-0 size-4 rounded-full bg-blue-600 border-4 border-white dark:border-gray-900">
        </div>

        <!-- Version Badge -->
        <div class="flex items-center gap-3 mb-3">
            <span
                class="inline-flex items-center px-3 py-1 rounded-full text-sm font-semibold bg-blue-100 text-blue-800 dark:bg-blue-900/30 dark:text-blue-400">
                {{ version }}
            </span>
            <span class="text-sm text-gray-500 dark:text-gray-400">{{ date }}</span>
        </div>

        <!-- Content Slot -->
        <div class="prose prose-gray dark:prose-invert max-w-none">
            <slot />
        </div>
    </div>
</template>

<script setup lang="ts">
defineProps({
    version: {
        type: String,
        required: true
    },
    date: {
        type: String,
        required: true
    }
})
</script>
