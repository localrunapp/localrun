<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

interface Summary extends Traffic {
  apps: { app: string, port: number, requests: number, visitors: number, errors: number, bytes_sent: number, bytes_received: number }[]
}

const REFRESH_EVERY = 3000

const { t, n, locale } = useI18n()
const { apps } = useApps()
const period = usePeriod()
const summary = ref<Summary>()

const isHere = (name: string, port: number) => apps.value?.some(app => app.port === port && app.name === name)

async function refresh() {
  if (document.hidden) return
  const asked = period.value
  const found = await invoke<Summary>('summary', { period: asked })
  if (asked === period.value) summary.value = found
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
  <div class="flex h-full flex-col">
    <header class="flex items-center justify-between px-6 pb-5 pt-8" data-tauri-drag-region>
      <h1 class="pointer-events-none text-2xl font-bold tracking-tight text-highlighted">{{ t('nav.traffic') }}</h1>
      <PeriodPicker />
    </header>
    <div v-if="summary" class="min-h-0 flex-1 overflow-y-auto border-t border-accented px-6 py-7">
      <TrafficOverview v-if="summary.requests" :traffic="summary" class="max-w-4xl">
        <table class="mt-8 w-full text-left text-sm">
          <thead class="text-toned">
            <tr class="border-b border-accented">
              <th class="py-2 font-medium">{{ t('traffic.app') }}</th>
              <th class="py-2 pl-4 text-right font-medium">{{ t('traffic.requests') }}</th>
              <th class="py-2 pl-4 text-right font-medium">{{ t('traffic.visitors') }}</th>
              <th class="py-2 pl-4 text-right font-medium">{{ t('traffic.received') }}</th>
              <th class="py-2 pl-4 text-right font-medium">{{ t('traffic.sent') }}</th>
              <th class="py-2 pl-4 text-right font-medium">{{ t('traffic.errors') }}</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-default tabular-nums text-highlighted">
            <tr v-for="row in summary.apps" :key="`${row.app}:${row.port}`">
              <td class="w-full max-w-0 truncate py-2.5">
                <NuxtLink v-if="isHere(row.app, row.port)" :to="`/apps/${row.port}`" class="font-bold underline-offset-4 hover:underline">{{ row.app }}</NuxtLink>
                <span v-else class="font-bold">{{ row.app }}</span>
                <span class="ml-2 font-mono text-toned">{{ row.port }}</span>
              </td>
              <td class="whitespace-nowrap py-2.5 pl-4 text-right">{{ n(row.requests) }}</td>
              <td class="whitespace-nowrap py-2.5 pl-4 text-right">{{ n(row.visitors) }}</td>
              <td class="whitespace-nowrap py-2.5 pl-4 text-right">{{ formatBytes(row.bytes_received, locale) }}</td>
              <td class="whitespace-nowrap py-2.5 pl-4 text-right">{{ formatBytes(row.bytes_sent, locale) }}</td>
              <td class="whitespace-nowrap py-2.5 pl-4 text-right" :class="{ 'font-bold text-error': row.errors }">{{ n(row.errors) }}</td>
            </tr>
          </tbody>
        </table>
        <p class="mt-3 text-sm text-toned">{{ t('traffic.kept') }}</p>
      </TrafficOverview>
      <div v-else>
        <p class="text-lg font-bold text-highlighted">{{ t(`traffic.empty.${period}`) }}</p>
        <p class="mt-1 max-w-prose text-toned">{{ t('traffic.emptyPrivate') }} {{ t('traffic.kept') }}</p>
      </div>
    </div>
  </div>
</template>
