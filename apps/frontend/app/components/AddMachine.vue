<script setup lang="ts">
const open = defineModel<boolean>('open', { default: false })
const { t } = useI18n()
const { add } = useMachines()

const systems = [{ value: 'macos', label: 'macOS' }, { value: 'linux', label: 'Linux' }, { value: 'windows', label: 'Windows' }]
const system = ref('linux')
const form = reactive({ name: '', host: '' })
const error = ref('')
const saving = ref(false)

const portalHost = location.hostname
const command = computed(() => {
  const url = `http://${portalHost}:8000/setup/install/${system.value}`
  return system.value === 'windows' ? `irm ${url} | iex` : `curl -fsSL ${url} | bash`
})

async function submit() {
  error.value = ''
  if (!form.name.trim() || !form.host.trim()) return error.value = t('machines.missingFields')
  saving.value = true
  try {
    await add({ name: form.name.trim(), host: form.host.trim() })
    Object.assign(form, { name: '', host: '' })
    open.value = false
  }
  catch (failure) {
    error.value = errorMessage(failure)
  }
  finally {
    saving.value = false
  }
}
</script>

<template>
  <UModal v-model:open="open" :title="t('machines.add')" :description="t('machines.addDescription')">
    <template #body>
      <h3 class="font-bold text-highlighted">{{ t('machines.withAgent') }} <span class="font-normal text-muted">{{ t('machines.beta') }}</span></h3>
      <p class="mt-1 text-toned">{{ t('machines.withAgentNote') }}</p>
      <USelect v-model="system" :items="systems" :aria-label="t('machines.system')" class="mt-3 w-36" />
      <div class="mt-3 flex items-start rounded-md bg-zinc-950 text-white">
        <code class="min-w-0 flex-1 p-3 font-mono text-sm [overflow-wrap:anywhere]">{{ command }}</code>
        <CopyButton :text="command" :label="t('copy.command')" class="m-1 text-white hover:bg-white/15" />
      </div>
      <p v-if="isLocalHost(portalHost)" class="mt-2 text-sm text-toned">{{ t('machines.localhostNote') }}</p>

      <form class="mt-8 border-t border-default pt-6" novalidate @submit.prevent="submit">
        <h3 class="font-bold text-highlighted">{{ t('machines.byAddress') }}</h3>
        <p class="mt-1 text-toned">{{ t('machines.byAddressNote') }}</p>
        <div class="mt-3 grid gap-4 sm:grid-cols-2">
          <UFormField :label="t('composer.name')"><UInput v-model="form.name" maxlength="255" class="w-full" /></UFormField>
          <UFormField :label="t('machines.address')"><UInput v-model="form.host" maxlength="255" placeholder="192.168.1.20" class="w-full" :ui="{ base: 'font-mono' }" /></UFormField>
        </div>
        <p v-if="error" role="alert" class="mt-3 font-medium text-error">{{ error }}</p>
        <UButton type="submit" class="mt-4" :loading="saving">{{ t('machines.add') }}</UButton>
      </form>
    </template>
  </UModal>
</template>
