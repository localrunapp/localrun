<script setup lang="ts">
interface LogEntry {
  id?: string | number
  timestamp: string
  level: string
  category: string
  message: string
  server_name?: string | null
}
type Message = { type: 'initial_logs', data: LogEntry[] } | { type: 'log_entry', data: LogEntry }

const LIMIT = 500
const ALL = 'all'

const { t, locale } = useI18n()
useHead({ title: () => t('nav.logs') })

const entries = ref<LogEntry[]>([])
const level = ref(ALL)
const search = ref('')

const { connected } = useSocket<Message>('/system/logs/stream', (message) => {
  if (message.type === 'initial_logs') entries.value = message.data
  else if (message.type === 'log_entry') entries.value = [message.data, ...entries.value].slice(0, LIMIT)
})

const levels = computed(() => [
  { value: ALL, label: t('logs.all') },
  { value: 'info', label: t('logs.info') },
  { value: 'warning', label: t('logs.warning') },
  { value: 'error', label: t('logs.error') },
])
const visible = computed(() => {
  const text = search.value.trim().toLowerCase()
  return entries.value.filter(entry => (level.value === ALL || entry.level === level.value)
    && (!text || `${entry.message} ${entry.category} ${entry.server_name ?? ''}`.toLowerCase().includes(text)))
})

function time(timestamp: string) {
  return new Date(timestamp).toLocaleString(locale.value, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit', second: '2-digit', hour12: false })
}
</script>

<template>
  <PageShell :title="t('nav.logs')">
    <template #actions>
      <p role="status" class="text-toned">{{ connected ? t('logs.live') : t('logs.connecting') }}</p>
    </template>
    <div class="flex flex-wrap gap-3">
      <UInput v-model="search" size="lg" icon="i-lucide-search" :placeholder="t('logs.search')" :aria-label="t('logs.search')" class="w-full sm:w-80" />
      <USelect v-model="level" size="lg" :items="levels" :aria-label="t('logs.level')" class="w-52" />
    </div>

    <ul v-if="visible.length" class="mt-6 font-mono text-sm">
      <li
        v-for="(entry, index) in visible"
        :key="entry.id ?? `${entry.timestamp}-${index}`"
        class="flex flex-wrap gap-x-5 border-t border-default py-2 md:grid md:grid-cols-[9.5rem_5rem_6rem_1fr]"
      >
        <time :datetime="entry.timestamp" class="text-toned">{{ time(entry.timestamp) }}</time>
        <span :class="{ 'font-bold text-error': entry.level === 'error', 'font-bold text-warning': entry.level === 'warning', 'text-toned': entry.level === 'info' }">{{ entry.level }}</span>
        <span class="text-toned">{{ entry.category }}</span>
        <span class="w-full text-highlighted [overflow-wrap:anywhere]"><template v-if="entry.server_name">{{ entry.server_name }}: </template>{{ entry.message }}</span>
      </li>
    </ul>
    <p v-else class="mt-10 text-lg text-toned">{{ entries.length ? t('logs.noMatches') : t('logs.empty') }}</p>
  </PageShell>
</template>
