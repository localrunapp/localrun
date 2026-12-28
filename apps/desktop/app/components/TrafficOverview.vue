<script setup lang="ts">
/** The figures, the chart and the lists that an app and the summary share. */
const { traffic, connections } = defineProps<{ traffic: Traffic, connections?: boolean }>()
const { t, n, locale } = useI18n()

const figures = computed(() => {
  const errors = { label: t('traffic.errors'), value: n(traffic.errors), bad: traffic.errors > 0 }
  const sent = { label: t('traffic.sent'), value: formatBytes(traffic.bytes_sent, locale.value), bad: false }
  const received = { label: t('traffic.received'), value: formatBytes(traffic.bytes_received, locale.value), bad: false }
  if (connections) return [{ label: t('traffic.connections'), value: n(traffic.requests), bad: false }, received, sent, errors]
  return [
    { label: t('traffic.requests'), value: n(traffic.requests), bad: false },
    { label: t('traffic.visitors'), value: n(traffic.visitors), bad: false },
    { label: t('traffic.time'), value: `${n(traffic.average_milliseconds)} ms`, bad: false },
    sent,
    errors,
  ]
})

const toItems = (counts: Count[]) => counts.map(({ name, requests }) => ({ label: name, requests }))
/** Cloudflare uses two codes that are not countries. */
function countryName(code: string, names: Intl.DisplayNames) {
  if (code === 'T1') return 'Tor'
  if (code === 'XX' || !/^[A-Z]{2}$/.test(code)) return t('traffic.unknown')
  return names.of(code)!
}
const lists = computed(() => {
  const names = new Intl.DisplayNames(locale.value, { type: 'region', fallback: 'code' })
  return [
    { title: t('traffic.paths'), items: toItems(traffic.paths), mono: true },
    { title: t('traffic.countries'), items: traffic.countries.map(({ name, requests }) => ({ label: countryName(name, names), requests })) },
    { title: t('traffic.devices'), items: traffic.devices.map(({ name, requests }) => ({ label: t(`traffic.${name}`), requests })) },
    { title: t('traffic.statuses'), items: toItems(traffic.statuses), mono: true },
  ].filter(({ items }) => items.length)
})
</script>

<template>
  <div>
    <dl class="flex flex-wrap justify-between gap-x-6 gap-y-4">
      <div v-for="figure in figures" :key="figure.label">
        <dt class="text-sm text-toned">{{ figure.label }}</dt>
        <dd class="mt-0.5 flex items-center gap-1.5 text-2xl font-semibold text-highlighted">
          <UIcon v-if="figure.bad" name="i-lucide-triangle-alert" class="size-5 text-error" />{{ figure.value }}
        </dd>
      </div>
    </dl>
    <TrafficBars :values="traffic.series" :start="traffic.series_start" :minutes="traffic.series_minutes" :connections="connections" class="mt-8" />
    <slot />
    <div v-if="lists.length" class="mt-8 grid grid-cols-2 gap-x-10 gap-y-8">
      <CountList v-for="list in lists" :key="list.title" v-bind="list" />
    </div>
  </div>
</template>
