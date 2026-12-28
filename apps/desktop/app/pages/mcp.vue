<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

interface Agents { enabled: boolean, url: string, token: string, error: string | null }

const TOOLS = ['list_apps', 'app_traffic', 'all_traffic', 'publish_options', 'unpublish_app', 'publish_app'] as const

const { t } = useI18n()
const errorText = useErrorText()
const toast = useToast()
const agents = ref<Agents>()
const client = ref('claude')

const clients = computed(() => {
  if (!agents.value) return []
  const { url, token } = agents.value
  const headers = { Authorization: `Bearer ${token}` }
  const json = (value: object) => JSON.stringify(value, null, 2)
  return [
    { value: 'claude', label: 'Claude Code', where: t('mcp.terminal'), text: `claude mcp add --transport http localrun ${url} --header "Authorization: Bearer ${token}"` },
    { value: 'cursor', label: 'Cursor', where: '~/.cursor/mcp.json', text: json({ mcpServers: { localrun: { url, headers } } }) },
    { value: 'vscode', label: 'VS Code', where: '.vscode/mcp.json', text: json({ servers: { localrun: { type: 'http', url, headers } } }) },
    { value: 'codex', label: 'Codex', where: '~/.codex/config.toml', text: `[mcp_servers.localrun]\nurl = "${url}"\nhttp_headers = { Authorization = "Bearer ${token}" }` },
  ]
})
const current = computed(() => clients.value.find(({ value }) => value === client.value))
const hidden = (text: string) => text.replace(agents.value!.token, '••••••••')

async function change(command: string, input = {}) {
  try {
    agents.value = await invoke<Agents>(command, input)
  }
  catch (error) {
    toast.add({ title: errorText(error), color: 'error' })
  }
}

async function renew() {
  await change('renew_agents_token')
  toast.add({ title: t('mcp.renewed'), color: 'success' })
}

onMounted(() => change('agents'))
</script>

<template>
  <div class="flex h-full flex-col">
    <h1 class="px-6 pb-5 pt-8 text-2xl font-bold tracking-tight text-highlighted" data-tauri-drag-region>MCP</h1>
    <div v-if="agents" class="min-h-0 flex-1 overflow-y-auto border-t border-accented px-6">
      <section class="max-w-4xl border-b border-accented py-7">
        <USwitch
          size="lg" :model-value="agents.enabled" :label="t('mcp.enable')" :description="t('mcp.enableText')"
          @update:model-value="enabled => change('set_agents_enabled', { enabled })"
        />
        <p v-if="agents.error" role="alert" class="mt-3 text-error">{{ errorText(agents.error) }}</p>
      </section>

      <section v-if="agents.enabled" class="grid max-w-4xl grid-cols-[11rem_minmax(0,1fr)] gap-6 border-b border-accented py-7">
        <h2 class="font-bold text-highlighted">{{ t('mcp.connect') }}</h2>
        <div>
          <div class="flex flex-wrap gap-1" role="group" :aria-label="t('mcp.connect')">
            <UButton
              v-for="item in clients" :key="item.value" :label="item.label" color="neutral" :aria-pressed="item.value === client"
              :variant="item.value === client ? 'solid' : 'ghost'" @click="() => { client = item.value }"
            />
          </div>
          <template v-if="current">
            <p class="mb-2 mt-4 text-sm text-toned">{{ current.where }}</p>
            <CodeBlock :text="current.text" :shown="hidden(current.text)" />
          </template>
          <UButton class="mt-4" color="neutral" variant="outline" :label="t('mcp.renew')" @click="renew" />
          <p class="mt-2 text-sm text-toned">{{ t('mcp.renewText') }}</p>
        </div>
      </section>

      <section class="grid max-w-4xl grid-cols-[11rem_1fr] gap-6 py-7">
        <h2 class="font-bold text-highlighted">{{ t('mcp.tools') }}</h2>
        <dl class="divide-y divide-default">
          <div v-for="tool in TOOLS" :key="tool" class="grid grid-cols-[9rem_1fr_auto] gap-4 py-2.5 text-sm first:pt-0">
            <dt class="font-mono text-highlighted">{{ tool }}</dt>
            <dd>{{ t(`mcp.${tool}`) }}</dd>
            <dd v-if="tool === 'publish_app'" class="font-medium text-highlighted">{{ t('mcp.asks') }}</dd>
          </div>
        </dl>
      </section>
    </div>
  </div>
</template>
