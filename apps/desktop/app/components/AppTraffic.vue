<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

const REFRESH_EVERY = 2000

const { port } = defineProps<{ port: number, live: boolean, connections: boolean }>()
const { t, n, locale } = useI18n()
const period = usePeriod()
const traffic = ref<Traffic>()

const time = computed(() => new Intl.DateTimeFormat(locale.value, { hour: '2-digit', minute: '2-digit', second: '2-digit', hour12: false }))

async function refresh() {
  if (document.hidden) return
  const asked = period.value
  const found = await invoke<Traffic>('traffic', { port, period: asked })
  if (asked === period.value) traffic.value = found
}
let timer: ReturnType<typeof setInterval>
onMounted(() => {
  refresh()
  timer = setInterval(refresh, REFRESH_EVERY)
})
onBeforeUnmount(() => clearInterval(timer))
watch(period, refresh)
</script>

<template>
  <div v-if="traffic">
    <div class="mb-6 flex items-center justify-between gap-4">
      <h2 class="text-lg font-bold text-highlighted">{{ t('nav.traffic') }}</h2>
      <PeriodPicker />
    </div>
    <template v-if="traffic.requests">
      <TrafficOverview :traffic="traffic" :connections="connections" />
      <section v-if="traffic.recent.length" class="mt-8">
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
      <p class="text-lg font-bold text-highlighted">{{ t(`traffic.empty.${period}`) }}</p>
      <p class="mt-1 max-w-prose text-toned">{{ live ? t('traffic.emptyLive') : t('traffic.emptyPrivate') }}</p>
    </div>
  </div>
</template>
