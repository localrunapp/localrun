<script setup lang="ts">
const { tunnel } = defineProps<{ tunnel: Tunnel }>()
const emit = defineEmits<{ close: [] }>()

const { t } = useI18n()
const { tunnels, update, remove } = useTunnels()

const form = reactive({
  name: tunnel.name,
  port: tunnel.port,
  provider_key: tunnel.provider_key,
  password: tunnel.tunnel_password ?? '',
})
const saving = ref(false)
const confirming = ref(false)
const error = ref('')

const providers = [{ value: 'cloudflare', label: 'Cloudflare' }, { value: 'pinggy', label: 'Pinggy' }]
const isLive = computed(() => tunnel.status === 'running')
const needsRestart = computed(() => isLive.value && (
  form.port !== tunnel.port
  || form.provider_key !== tunnel.provider_key
  || form.password !== (tunnel.tunnel_password ?? '')
))

async function save() {
  error.value = ''
  const port = Number(form.port)
  if (!form.name.trim()) return error.value = t('editor.missingName')
  if (!Number.isInteger(port) || port < 1 || port > 65535) return error.value = t('composer.badPort')
  const target = tunnelTarget({ host: tunnel.host, port })
  const taken = tunnels.value.find(item => item.id !== tunnel.id && tunnelTarget(item) === target)
  if (taken) return error.value = t('composer.taken', { name: taken.name })

  const changes: Partial<TunnelInput> = {
    name: form.name.trim(),
    provider_key: form.provider_key,
    tunnel_password: form.password || null,
  }
  if (port !== tunnel.port) changes.port = port

  saving.value = true
  try {
    const change = update(tunnel, changes, needsRestart.value)
    if (needsRestart.value) emit('close')
    await change
    emit('close')
  }
  catch (failure) {
    error.value = errorMessage(failure)
  }
  finally {
    saving.value = false
  }
}

async function confirmRemoval() {
  saving.value = true
  try {
    await remove(tunnel.id)
    emit('close')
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
  <USlideover
    default-open :title="tunnel.name" :description="t('editor.description')"
    @update:open="open => { if (!open) emit('close') }"
  >
    <template #body>
      <form id="tunnel-editor" class="grid gap-5" novalidate @submit.prevent="save">
        <UFormField :label="t('composer.name')">
          <UInput v-model="form.name" size="lg" maxlength="255" class="w-full" />
        </UFormField>
        <UFormField :label="t('composer.port')">
          <UInput v-model="form.port" size="lg" inputmode="numeric" maxlength="5" class="w-full" :ui="{ base: 'font-mono' }" />
        </UFormField>
        <UFormField :label="t('composer.provider')">
          <USelect v-model="form.provider_key" size="lg" :items="providers" class="w-full" />
        </UFormField>
        <UFormField :label="t('composer.password')" :help="t('editor.passwordHelp')">
          <PasswordInput v-model="form.password" size="lg" autocomplete="off" maxlength="100" class="w-full" />
        </UFormField>
        <p v-if="needsRestart" class="border-l-4 border-primary pl-3 text-toned">{{ t('editor.restartNote') }}</p>
        <p v-if="error" role="alert" class="font-medium text-error">{{ error }}</p>
      </form>

      <div class="mt-10 border-t border-default pt-5">
        <template v-if="confirming">
          <p class="font-medium text-highlighted">{{ t('editor.confirmRemoval') }}</p>
          <div class="mt-3 flex gap-2">
            <UButton color="error" :loading="saving" @click="confirmRemoval">{{ t('editor.remove') }}</UButton>
            <UButton color="neutral" variant="ghost" @click="() => { confirming = false }">{{ t('editor.keep') }}</UButton>
          </div>
        </template>
        <UButton v-else color="error" variant="ghost" icon="i-lucide-trash-2" class="-ml-2.5" @click="() => { confirming = true }">
          {{ t('editor.remove') }}
        </UButton>
      </div>
    </template>
    <template #footer>
      <UButton type="submit" form="tunnel-editor" size="lg" :loading="saving">
        {{ needsRestart ? t('editor.saveAndRestart') : t('editor.save') }}
      </UButton>
    </template>
  </USlideover>
</template>
