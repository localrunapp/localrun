<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

const PERMISSIONS = ['Account · Cloudflare Tunnel · Edit', 'Zone · DNS · Edit', 'Zone · Zone · Read']
const KEYS = [{ key: 'argotunnel', type: 'edit' }, { key: 'dns', type: 'edit' }, { key: 'zone', type: 'read' }]
const TOKEN_PAGE = `https://dash.cloudflare.com/profile/api-tokens?permissionGroupKeys=${encodeURIComponent(JSON.stringify(KEYS))}&accountId=*&zoneId=all&name=LocalRun`

const { t } = useI18n()
const errorText = useErrorText()
const { add } = useAccounts()
const open = ref(false)
const token = ref('')
const busy = ref(false)
const error = ref('')

async function submit() {
  error.value = ''
  busy.value = true
  try {
    await add(token.value)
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
  <UModal v-model:open="open" :title="t('connect.title', { name: 'Cloudflare' })" :description="t('connect.text')">
    <UButton color="neutral" variant="outline" :label="t('connect.submit')" :aria-label="t('connect.title', { name: 'Cloudflare' })" />
    <template #body>
      <p class="text-highlighted">{{ t('connect.create') }}</p>
      <ul class="mt-2 font-mono text-sm text-toned">
        <li v-for="permission in PERMISSIONS" :key="permission">{{ permission }}</li>
      </ul>
      <UButton class="mt-3" color="neutral" variant="outline" icon="i-lucide-external-link" :label="t('connect.openPage')" @click="() => { invoke('open_url', { url: TOKEN_PAGE }) }" />
      <form class="mt-6" @submit.prevent="submit">
        <UFormField :label="t('connect.token')" :error="error || undefined" :help="t('connect.stored')">
          <UInput v-model="token" type="password" autocomplete="off" class="w-full font-mono" />
        </UFormField>
        <UButton type="submit" class="mt-5" :loading="busy" :disabled="!token.trim()" :label="t('connect.submit')" />
      </form>
    </template>
  </UModal>
</template>
