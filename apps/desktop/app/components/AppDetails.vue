<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

const { app } = defineProps<{ app: App }>()
const emit = defineEmits<{ close: [] }>()

const USAGE_EVERY = 2000

const { t, n } = useI18n()
const { events, failures, publish, unpublish } = useApps()
const usage = ref<{ cpu: number, memory: number } | null>(null)

const history = computed(() => events.value.filter(event => event.port === app.port).slice(0, 8))
const local = computed(() => `http://localhost:${app.port}`)
const memory = computed(() => usage.value && `${n(usage.value.memory / 1024 / 1024, { maximumFractionDigits: 0 })} MB`)
const cpu = computed(() => usage.value && `${n(usage.value.cpu, { maximumFractionDigits: 1 })} %`)

const facts = computed(() => [
  { label: app.source === 'docker' ? t('details.image') : t('details.program'), value: app.runs_on },
  { label: t('details.folder'), value: app.folder },
  { label: t('details.process'), value: app.pid },
  { label: t('details.memory'), value: memory.value },
  { label: t('details.cpu'), value: cpu.value },
].filter(({ value }) => value))

async function readUsage() {
  usage.value = await invoke('usage', { port: app.port })
}
let timer: ReturnType<typeof setInterval>
onMounted(() => {
  readUsage()
  timer = setInterval(readUsage, USAGE_EVERY)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <USlideover :open="true" :title="app.name" :description="`localhost:${app.port}`" @update:open="emit('close')">
    <template #body>
      <section>
        <h3 class="font-bold text-highlighted">{{ t('details.address') }}</h3>
        <div v-if="app.url" class="mt-3 rounded-md bg-internet p-4 text-on-internet">
          <p class="font-mono text-sm [overflow-wrap:anywhere]" data-selectable>{{ app.url }}</p>
          <div class="mt-3 flex gap-2">
            <UButton class="bg-on-internet text-white hover:bg-on-internet/85 active:bg-on-internet/85 focus-visible:outline-on-internet" :label="t('details.open')" icon="i-lucide-external-link" @click="invoke('open_url', { url: app.url })" />
            <CopyButton :text="app.url" :label="t('app.copy')" class="text-on-internet hover:bg-on-internet/10" />
          </div>
        </div>
        <p v-else-if="failures[app.port]" class="mt-2 text-error [overflow-wrap:anywhere]">{{ failures[app.port] }}</p>
        <p v-else class="mt-1 text-toned">{{ app.visibility === 'opening' ? t('app.opening') : t('details.private') }}</p>
        <div class="mt-3 flex gap-2">
          <UButton v-if="app.visibility === 'private'" :label="t('details.publish')" @click="() => { publish(app.port) }" />
          <UButton v-else color="neutral" variant="outline" :label="t('details.unpublish')" @click="unpublish(app.port)" />
          <UButton color="neutral" variant="outline" :label="t('details.openLocal')" @click="invoke('open_url', { url: local })" />
        </div>
      </section>

      <section v-if="facts.length" class="mt-8">
        <h3 class="font-bold text-highlighted">{{ t('details.app') }}</h3>
        <dl class="mt-2 divide-y divide-default">
          <div v-for="fact in facts" :key="fact.label" class="grid grid-cols-[7rem_1fr] gap-3 py-2 text-sm">
            <dt class="text-toned">{{ fact.label }}</dt>
            <dd class="font-mono text-highlighted [overflow-wrap:anywhere]" data-selectable>{{ fact.value }}</dd>
          </div>
        </dl>
        <UButton v-if="app.folder" class="mt-2" color="neutral" variant="outline" icon="i-lucide-folder-open" :label="t('details.openFolder')" @click="invoke('open_folder', { port: app.port })" />
      </section>

      <section v-if="history.length" class="mt-8">
        <h3 class="font-bold text-highlighted">{{ t('nav.activity') }}</h3>
        <EventList :events="history" compact class="mt-2" />
      </section>
    </template>
  </USlideover>
</template>
