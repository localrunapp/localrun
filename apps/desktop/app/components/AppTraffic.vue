<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

interface Count { name: string, requests: number }
interface Traffic {
  requests: number
  visitors: number
  errors: number
  bytes_received: number
  bytes_sent: number
  average_milliseconds: number
  per_minute: number[]
  paths: Count[]
  countries: Count[]
  devices: ['phone' | 'computer' | 'program', number][]
  statuses: Count[]
  recent: { id: number, at: number, method: string, path: string, status: number, milliseconds: number }[]
}

const REFRESH_EVERY = 2000

const { port } = defineProps<{ port: number, live: boolean }>()
const { t, n, locale } = useI18n()
const traffic = ref<Traffic>()

const figures = computed(() => traffic.value && [
  { label: t('traffic.requests'), value: n(traffic.value.requests) },
  { label: t('traffic.visitors'), value: n(traffic.value.visitors) },
  { label: t('traffic.time'), value: `${n(traffic.value.average_milliseconds)} ms` },
  { label: t('traffic.sent'), value: formatBytes(traffic.value.bytes_sent, locale.value) },
  { label: t('traffic.errors'), value: n(traffic.value.errors), bad: traffic.value.errors > 0 },
])

const toItems = (counts: Count[]) => counts.map(({ name, requests }) => ({ label: name, requests }))
/** Cloudflare uses two codes that are not countries. */
function countryName(code: string, names: Intl.DisplayNames) {
  if (code === 'T1') return 'Tor'
  if (code === 'XX' || !/^[A-Z]{2}$/.test(code)) return t('traffic.unknown')
  return names.of(code)!
}
const countries = computed(() => {
  const names = new Intl.DisplayNames(locale.value, { type: 'region', fallback: 'code' })
  return (traffic.value?.countries ?? []).map(({ name, requests }) => ({ label: countryName(name, names), requests }))
})
const devices = computed(() => (traffic.value?.devices ?? []).map(([device, requests]) => ({ label: t(`traffic.${device}`), requests })))
const time = computed(() => new Intl.DateTimeFormat(locale.value, { hour: '2-digit', minute: '2-digit', second: '2-digit', hour12: false }))

async function refresh() {
  if (!document.hidden) traffic.value = await invoke<Traffic>('traffic', { port })
}
let timer: ReturnType<typeof setInterval>
onMounted(() => {
  refresh()
  timer = setInterval(refresh, REFRESH_EVERY)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <div v-if="traffic">
    <template v-if="traffic.requests">
      <dl class="flex flex-wrap justify-between gap-x-6 gap-y-4">
        <div v-for="figure in figures" :key="figure.label">
          <dt class="text-sm text-toned">{{ figure.label }}</dt>
          <dd class="mt-0.5 flex items-center gap-1.5 text-2xl font-semibold text-highlighted">
            <UIcon v-if="figure.bad" name="i-lucide-triangle-alert" class="size-5 text-error" />{{ figure.value }}
          </dd>
        </div>
      </dl>
      <p class="mt-3 text-sm text-toned">{{ t('traffic.since') }}</p>

      <MinuteBars :values="traffic.per_minute" class="mt-8" />

      <div class="mt-8 grid grid-cols-2 gap-x-10 gap-y-8">
        <CountList :title="t('traffic.paths')" :items="toItems(traffic.paths)" mono />
        <CountList v-if="countries.length" :title="t('traffic.countries')" :items="countries" />
        <CountList :title="t('traffic.devices')" :items="devices" />
        <CountList :title="t('traffic.statuses')" :items="toItems(traffic.statuses)" mono />
      </div>

      <section class="mt-8">
        <h3 class="font-bold text-highlighted">{{ t('traffic.recent') }}</h3>
        <table class="mt-2 w-full table-fixed text-left font-mono text-sm">
          <thead class="sr-only">
            <tr><th>{{ t('traffic.at') }}</th><th>{{ t('traffic.method') }}</th><th>{{ t('traffic.path') }}</th><th>{{ t('traffic.status') }}</th><th>{{ t('traffic.time') }}</th></tr>
          </thead>
          <tbody class="divide-y divide-default">
            <tr v-for="request in traffic.recent" :key="request.id">
              <td class="w-20 py-1.5 text-toned">{{ time.format(request.at) }}</td>
              <td class="w-18 py-1.5 text-toned">{{ request.method }}</td>
              <td class="truncate py-1.5 text-highlighted" :title="request.path">{{ request.path }}</td>
              <td class="w-14 py-1.5 text-right" :class="request.status >= 500 ? 'font-bold text-error' : 'text-highlighted'">{{ request.status }}</td>
              <td class="w-22 py-1.5 text-right text-toned">{{ n(request.milliseconds) }} ms</td>
            </tr>
          </tbody>
        </table>
      </section>
    </template>
    <div v-else>
      <p class="text-lg font-bold text-highlighted">{{ t('traffic.empty') }}</p>
      <p class="mt-1 max-w-prose text-toned">{{ live ? t('traffic.emptyLive') : t('traffic.emptyPrivate') }}</p>
    </div>
  </div>
</template>
