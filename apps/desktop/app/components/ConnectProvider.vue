<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

const PAGES = { ngrok: 'https://dashboard.ngrok.com/get-started/your-authtoken', pinggy: 'https://dashboard.pinggy.io' }

const { provider } = defineProps<{ provider: 'ngrok' | 'pinggy' }>()
const { t } = useI18n()
const errorText = useErrorText()
const { connect } = useWays()
const open = ref(false)
const token = ref('')
const busy = ref(false)
const error = ref('')

async function submit() {
  error.value = ''
  busy.value = true
  try {
    await connect(provider, token.value)
    open.value = false
  }
  catch (failure) {
    error.value = errorText(failure)
  }
  finally {
    busy.value = false
  }
}

watch(open, () => {
  token.value = ''
  error.value = ''
})
</script>

<template>
  <UModal v-model:open="open" :title="t('connect.title', { name: PROVIDERS[provider] })" :description="t(`connect.${provider}`)">
    <UButton color="neutral" variant="outline" :label="t('connect.submit')" :aria-label="t('connect.title', { name: PROVIDERS[provider] })" />
    <template #body>
      <UButton color="neutral" variant="outline" icon="i-lucide-external-link" :label="t('connect.find', { name: PROVIDERS[provider] })" @click="() => { invoke('open_url', { url: PAGES[provider] }) }" />
      <form class="mt-6" @submit.prevent="submit">
        <UFormField :label="t('connect.token')" :error="error || undefined" :help="t('connect.stored')">
          <UInput v-model="token" type="password" autocomplete="off" class="w-full font-mono" />
        </UFormField>
        <UButton type="submit" class="mt-5" :loading="busy" :disabled="!token.trim()" :label="t('connect.submit')" />
      </form>
    </template>
  </UModal>
</template>
