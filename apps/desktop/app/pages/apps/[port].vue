<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

const USAGE_EVERY = 2000

const { t, n, locale } = useI18n()
const errorText = useErrorText()
const route = useRoute()
const port = Number(route.params.port)
const { apps, events, failures, publish, unpublish } = useApps()

const app = computed(() => apps.value?.find(item => item.port === port))
const live = computed(() => app.value?.visibility === 'internet')
/** Publishing now would use what was saved before. */
const unsaved = ref(false)
const usage = ref<{ cpu: number, memory: number } | null>(null)
const history = computed(() => events.value.filter(event => event.port === port).slice(0, 6))

const facts = computed(() => app.value
  ? [
      { label: app.value.source === 'docker' ? t('details.image') : t('details.program'), value: app.value.runs_on },
      { label: t('details.folder'), value: app.value.folder },
      { label: t('details.process'), value: app.value.pid },
      { label: t('details.memory'), value: usage.value && formatBytes(usage.value.memory, locale.value) },
      { label: t('details.cpu'), value: usage.value && `${n(usage.value.cpu, { maximumFractionDigits: 1 })} %` },
    ].filter(({ value }) => value)
  : [])

watch(() => [app.value?.visibility, app.value?.provider, app.value?.protocol, app.value?.host].join(), () => { unsaved.value = false })

async function readUsage() {
  if (!document.hidden) usage.value = await invoke('usage', { port })
}
let timer: ReturnType<typeof setInterval>
onMounted(() => {
  readUsage()
  timer = setInterval(readUsage, USAGE_EVERY)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <div class="flex h-full flex-col">
    <header class="flex items-center gap-4 px-6 pb-5 pt-8" data-tauri-drag-region>
      <UButton to="/" color="neutral" variant="ghost" icon="i-lucide-arrow-left" :aria-label="t('details.back')" class="-ml-2" />
      <div v-if="app" class="min-w-0 flex-1" data-tauri-drag-region>
        <h1 class="truncate text-2xl font-bold tracking-tight text-highlighted">{{ app.name }}</h1>
      </div>
      <template v-if="app">
        <UButton v-if="app.protocol === 'http'" color="neutral" variant="outline" :label="t('details.openLocal')" @click="() => { invoke('open_url', { url: `http://localhost:${port}` }) }" />
        <UButton v-if="app.visibility === 'private'" :label="t('details.publish')" :disabled="unsaved" @click="() => { publish(port) }" />
        <UButton v-else color="neutral" variant="outline" :label="t('details.unpublish')" @click="() => { unpublish(port) }" />
      </template>
    </header>

    <div v-if="app" class="min-h-0 flex-1 overflow-y-auto border-t border-accented">
      <div v-if="live" class="flex items-center gap-3 bg-internet px-6 py-4 text-on-internet">
        <div class="min-w-0 flex-1">
          <p class="font-mono font-medium [overflow-wrap:anywhere]" data-selectable>{{ app.url }}</p>
          <AppHealth :app="app" class="mt-1" />
        </div>
        <p class="shrink-0 text-sm">{{ app.protocol.toUpperCase() }} · {{ PROVIDERS[app.provider] }}</p>
        <CopyButton :text="app.url!" :label="t('app.copy')" class="text-on-internet hover:bg-on-internet/10" />
        <UButton
          v-if="app.protocol === 'http'"
          class="bg-on-internet text-white hover:bg-on-internet/85 active:bg-on-internet/85 focus-visible:outline-on-internet"
          icon="i-lucide-external-link" :label="t('details.open')" @click="() => { invoke('open_url', { url: app!.url }) }"
        />
      </div>
      <div v-else class="border-b border-accented px-6 py-5">
        <p v-if="app.visibility === 'opening'" class="text-toned" role="status">{{ app.reopening ? t('app.reopening') : t('app.opening') }}</p>
        <AddressForm v-else :key="`${app.provider} ${app.protocol} ${app.host}`" :app="app" @changed="value => { unsaved = value }" />
        <p v-if="failures[port]" role="alert" class="mt-3 text-error [overflow-wrap:anywhere]">{{ errorText(failures[port]) }}</p>
      </div>

      <div class="grid grid-cols-[minmax(0,1fr)_17rem] gap-10 px-6 py-7">
        <AppTraffic :port="port" :live="live" :connections="app.protocol !== 'http'" />
        <aside class="space-y-8">
          <section>
            <h2 class="font-bold text-highlighted">localhost:{{ port }}</h2>
            <dl class="mt-2 divide-y divide-default text-sm">
              <div v-for="fact in facts" :key="fact.label" class="py-2">
                <dt class="text-toned">{{ fact.label }}</dt>
                <dd class="font-mono text-highlighted [overflow-wrap:anywhere]" data-selectable>{{ fact.value }}</dd>
              </div>
            </dl>
            <UButton v-if="app.folder" class="mt-2" color="neutral" variant="outline" icon="i-lucide-folder-open" :label="t('details.openFolder')" @click="() => { invoke('open_folder', { port }) }" />
          </section>
          <section v-if="history.length">
            <h2 class="font-bold text-highlighted">{{ t('nav.activity') }}</h2>
            <EventList :events="history" compact class="mt-1" />
          </section>
        </aside>
      </div>
    </div>
    <p v-else-if="apps" class="border-t border-accented px-6 py-10 text-toned">{{ t('details.gone', { port }) }}</p>
  </div>
</template>
