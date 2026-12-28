<script setup lang="ts">
/** Requests over time, oldest first. */
const { values, start, minutes, connections } = defineProps<{ values: number[], start: number, minutes: number, connections?: boolean }>()

const HOUR = 60
const DAY = 24 * HOUR

const { t, n, locale } = useI18n()
const active = ref<number>()

const highest = computed(() => Math.max(...values, 0))
const total = computed(() => values.reduce((sum, value) => sum + value, 0))
const shown = computed(() => active.value === undefined ? amount(total.value) : `${when(active.value)}: ${amount(values[active.value]!)}`)

const time = computed(() => new Intl.DateTimeFormat(locale.value, { hour: '2-digit', minute: '2-digit', hour12: false }))
const day = computed(() => new Intl.DateTimeFormat(locale.value, { weekday: 'short', day: 'numeric', month: 'short' }))

const amount = (count: number) => t(connections ? 'traffic.connectionCount' : 'traffic.requestCount', { count: n(count) }, count)
const startOf = (index: number) => start + index * minutes * 60_000

function when(index: number) {
  if (minutes >= DAY) return day.value.format(startOf(index))
  const from = time.value.format(startOf(index))
  if (minutes < HOUR) return from
  const range = `${from}–${time.value.format(startOf(index + 1))}`
  return minutes > HOUR ? `${day.value.format(startOf(index))}, ${range}` : range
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
      <span>{{ minutes > HOUR ? day.format(start) : time.format(start) }}</span>
      <span>{{ minutes > HOUR ? t('traffic.today') : t('traffic.now') }}</span>
    </div>
  </figure>
</template>
