<script setup lang="ts">
const { value = 0 } = defineProps<{ label: string, value?: number }>()
const percent = computed(() => Math.round(Math.min(100, Math.max(0, value))))
</script>

<template>
  <div>
    <div class="flex items-baseline justify-between gap-3">
      <span class="text-toned">{{ label }}</span>
      <span class="font-mono font-medium text-highlighted">{{ percent }}%</span>
    </div>
    <div
      role="meter" :aria-label="label" :aria-valuenow="percent" aria-valuemin="0" aria-valuemax="100"
      class="mt-1.5 h-2 bg-accented"
    >
      <div class="h-full transition-[width] duration-500" :class="percent >= 90 ? 'bg-error' : 'bg-primary'" :style="{ width: `${percent}%` }" />
    </div>
  </div>
</template>
