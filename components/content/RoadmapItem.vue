<template>
    <div class="relative pl-8 pb-8 border-l-2 border-gray-200 dark:border-gray-700 last:border-l-0 last:pb-0">
        <!-- Timeline Dot with Status Color and Pulse for In Progress -->
        <div class="absolute -left-[9px] top-0">
            <span v-if="status === 'in-progress'" class="relative flex size-4">
                <span
                    class="animate-ping absolute inline-flex h-full w-full rounded-full bg-blue-400 opacity-75"></span>
                <span class="relative inline-flex rounded-full size-4 border-4 border-white dark:border-gray-900"
                    :class="statusColor"></span>
            </span>
            <div v-else class="size-4 rounded-full border-4 border-white dark:border-gray-900" :class="statusColor">
            </div>
        </div>

        <!-- Header -->
        <div class="mb-3">
            <div class="flex items-center gap-3 mb-2">
                <span class="inline-flex items-center px-3 py-1 rounded-full text-xs font-semibold"
                    :class="statusBadgeClass">
                    {{ statusText }}
                </span>
                <span class="text-sm text-gray-500 dark:text-gray-400">{{ quarter }}</span>
            </div>
            <h3 class="text-xl font-bold text-gray-800 dark:text-white">{{ title }}</h3>
        </div>

        <!-- Content Slot -->
        <div class="prose prose-gray dark:prose-invert max-w-none">
            <slot />
        </div>
    </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps({
    title: {
        type: String,
        required: true
    },
    quarter: {
        type: String,
        required: true
    },
    status: {
        type: String as () => 'completed' | 'in-progress' | 'planned',
        default: 'planned'
    }
})

const statusColor = computed(() => {
    switch (props.status) {
        case 'completed':
            return 'bg-green-600'
        case 'in-progress':
            return 'bg-blue-600'
        case 'planned':
            return 'bg-gray-400 dark:bg-gray-600'
        default:
            return 'bg-gray-400'
    }
})

const statusBadgeClass = computed(() => {
    switch (props.status) {
        case 'completed':
            return 'bg-green-100 text-green-800 dark:bg-green-900/30 dark:text-green-400'
        case 'in-progress':
            return 'bg-blue-100 text-blue-800 dark:bg-blue-900/30 dark:text-blue-400'
        case 'planned':
            return 'bg-gray-100 text-gray-800 dark:bg-gray-800 dark:text-gray-400'
        default:
            return 'bg-gray-100 text-gray-800'
    }
})

const statusText = computed(() => {
    switch (props.status) {
        case 'completed':
            return 'Completado'
        case 'in-progress':
            return 'En Progreso'
        case 'planned':
            return 'Planificado'
        default:
            return 'Planificado'
    }
})
</script>
