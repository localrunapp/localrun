<script setup lang="ts">
const { machine } = defineProps<{ machine: Machine }>()
defineEmits<{ install: [] }>()

const SCAN_TIMEOUT = 15000

const { t } = useI18n()
const toast = useToast()
const { rename, remove, scan, refresh } = useMachines()

const stats = ref<MachineStats>()
const agentStatus = ref(machine.agent_status)
const online = computed(() => agentStatus.value === 'connected')

const apps = ref<FoundApp[]>()
const scanning = ref(false)
let scanTimer: ReturnType<typeof setTimeout> | undefined

function endScan(services: DetectedService[]) {
  clearTimeout(scanTimer)
  apps.value = toFoundApps(services)
  scanning.value = false
}

type Message =
  | { type: 'stats_update', data: MachineStats }
  | { type: 'agent_status_change', agent_status: string }
  | { type: 'scan_status', status: string, services?: DetectedService[] }

useSocket<Message>(`/servers/${machine.id}/stats`, (message) => {
  if (message.type === 'stats_update') {
    stats.value = message.data
    agentStatus.value = 'connected'
  }
  else if (message.type === 'agent_status_change') {
    agentStatus.value = message.agent_status
    if (!online.value) stats.value = undefined
  }
  else if (message.type === 'scan_status' && message.status === 'completed' && scanning.value) {
    endScan(message.services ?? [])
  }
})

async function findApps() {
  scanning.value = true
  // The agent does not answer when it finds nothing
  scanTimer = setTimeout(endScan, SCAN_TIMEOUT, [])
  try {
    await scan(machine.id)
  }
  catch (error) {
    clearTimeout(scanTimer)
    scanning.value = false
    toast.add({ title: t('machines.scanFailed'), description: errorMessage(error), color: 'error' })
  }
}
onBeforeUnmount(() => clearTimeout(scanTimer))

const dialog = ref<'rename' | 'remove'>()
const newName = ref(machine.name)
const saving = ref(false)

async function apply(action: () => Promise<void>) {
  saving.value = true
  try {
    await action()
    dialog.value = undefined
  }
  catch (error) {
    toast.add({ title: t('machines.saveFailed'), description: errorMessage(error), color: 'error' })
    await refresh().catch(() => {})
  }
  finally {
    saving.value = false
  }
}

const menu = computed(() => [[
  { label: t('machines.rename'), icon: 'i-lucide-pencil', onSelect: () => { dialog.value = 'rename' } },
  ...(machine.is_local ? [] : [{ label: t('machines.remove'), icon: 'i-lucide-trash-2', color: 'error' as const, onSelect: () => { dialog.value = 'remove' } }]),
]])

function publishLink(app: FoundApp) {
  return { path: '/', query: { port: app.port, name: app.name || undefined, machine: machine.is_local ? undefined : machine.id } }
}
</script>

<template>
  <li class="border-t-2 border-accented py-6">
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div class="min-w-0">
        <h2 class="truncate text-xl font-bold text-highlighted">{{ machine.name }}</h2>
        <p class="mt-1 text-toned">
          <span class="font-mono">{{ machineAddress(machine) }}</span>
          <template v-if="machine.os_type"> · {{ machine.os_type }}</template>
          · {{ online ? t('machines.agentOn') : t('machines.agentOff') }}
        </p>
      </div>
      <div class="flex items-center gap-2">
        <template v-if="online">
          <UButton color="neutral" variant="outline" icon="i-lucide-radar" :loading="scanning" @click="findApps">{{ t('machines.findApps') }}</UButton>
          <UButton color="neutral" variant="outline" icon="i-lucide-square-terminal" :to="`/machines/${machine.id}`">{{ t('machines.terminal') }}</UButton>
        </template>
        <UButton v-else color="neutral" variant="outline" icon="i-lucide-download" @click="$emit('install')">{{ t('machines.installAgent') }}</UButton>
        <UDropdownMenu :items="menu">
          <UButton color="neutral" variant="ghost" icon="i-lucide-ellipsis" :aria-label="t('machines.more', { name: machine.name })" />
        </UDropdownMenu>
      </div>
    </div>

    <div v-if="stats" class="mt-6 grid max-w-4xl gap-x-10 gap-y-4 sm:grid-cols-3">
      <UsageMeter :label="t('machines.cpu')" :value="stats.cpu_percent" />
      <UsageMeter :label="t('machines.memory')" :value="stats.memory_percent" />
      <UsageMeter :label="t('machines.disk')" :value="stats.disk_percent" />
    </div>

    <div v-if="apps && !scanning" class="mt-6">
      <p v-if="!apps.length" class="text-toned">{{ t('machines.noApps') }}</p>
      <ul v-else class="max-w-2xl">
        <li v-for="app in apps" :key="app.port" class="flex items-center gap-4 border-t border-default py-2">
          <span class="w-16 font-mono font-medium text-highlighted">{{ app.port }}</span>
          <span class="min-w-0 flex-1 truncate text-toned">{{ app.name || t('machines.unknownApp') }}</span>
          <UButton variant="ghost" trailing-icon="i-lucide-arrow-right" :to="publishLink(app)">{{ t('composer.publish') }}</UButton>
        </li>
      </ul>
    </div>

    <UModal :open="dialog === 'rename'" :title="t('machines.rename')" @update:open="dialog = undefined">
      <template #body>
        <form :id="`rename-${machine.id}`" @submit.prevent="newName.trim() && apply(() => rename(machine.id, newName.trim()))">
          <UFormField :label="t('composer.name')"><UInput v-model="newName" size="lg" maxlength="255" class="w-full" /></UFormField>
        </form>
      </template>
      <template #footer>
        <UButton type="submit" :form="`rename-${machine.id}`" :loading="saving">{{ t('editor.save') }}</UButton>
      </template>
    </UModal>
    <UModal :open="dialog === 'remove'" :title="t('machines.confirmRemoval', { name: machine.name })" :description="t('machines.removalNote')" @update:open="dialog = undefined">
      <template #footer>
        <UButton color="error" :loading="saving" @click="apply(() => remove(machine.id))">{{ t('machines.remove') }}</UButton>
        <UButton color="neutral" variant="ghost" @click="dialog = undefined">{{ t('editor.keep') }}</UButton>
      </template>
    </UModal>
  </li>
</template>
