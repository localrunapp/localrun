<script setup lang="ts">
/** Requests of each minute, oldest first. */
const { values } = defineProps<{ values: number[] }>()

const { t, n } = useI18n()
const active = ref<number>()

const highest = computed(() => Math.max(...values, 0))
const total = computed(() => values.reduce((sum, value) => sum + value, 0))
const shown = computed(() => active.value === undefined
  ? t('traffic.lastHour', { count: n(total.value) }, total.value)
  : `${ago(active.value)}: ${t('traffic.requestCount', { count: n(values[active.value]!) }, values[active.value]!)}`)

function ago(index: number) {
  const minutes = values.length - 1 - index
  return minutes ? t('traffic.minutesAgo', { count: minutes }, minutes) : t('traffic.now')
}
</script>

<template>
  <figure>
    <figcaption class="flex justify-between text-sm">
      <span class="text-highlighted">{{ shown }}</span>
      <span v-if="highest" class="text-toned">{{ t('traffic.highest', { count: n(highest) }) }}</span>
    </figcaption>
    <div class="mt-3 flex h-28 items-end border-b border-accented" @mouseleave="active = undefined">
      <div v-for="(value, index) in values" :key="index" class="flex h-full flex-1 items-end px-px" @mouseenter="active = index">
        <div
          v-if="value" class="w-full rounded-t-[2px] bg-primary" :class="{ 'opacity-50': active !== undefined && active !== index }"
          :style="{ height: `max(3px, ${value / highest * 100}%)` }"
        />
      </div>
    </div>
    <div class="mt-1.5 flex justify-between text-sm text-toned" aria-hidden="true">
      <span>{{ t('traffic.minutesAgo', { count: 60 }, 60) }}</span>
      <span>{{ t('traffic.now') }}</span>
    </div>
  </figure>
</template>
