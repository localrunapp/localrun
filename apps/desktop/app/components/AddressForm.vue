<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

const RANDOM = 'random'

const { app } = defineProps<{ app: App }>()
const { t } = useI18n()
const errorText = useErrorText()
const { domains, refresh: refreshAccounts } = useAccounts()
const { refresh } = useApps()

const domain = ref(RANDOM)
const name = ref('')
const saving = ref(false)
const error = ref('')

const options = computed(() => [
  { value: RANDOM, label: t('address.random') },
  ...domains.value.map(value => ({ value, label: value })),
])
const chosen = computed(() => {
  if (domain.value === RANDOM) return null
  const label = name.value.trim().toLowerCase()
  return label ? `${label}.${domain.value}` : domain.value
})
const changed = computed(() => chosen.value !== app.host)

function restore() {
  const current = domains.value.filter(value => app.host === value || app.host?.endsWith(`.${value}`)).sort((one, other) => other.length - one.length)[0]
  domain.value = current ?? RANDOM
  name.value = current && app.host !== current ? app.host!.slice(0, -current.length - 1) : ''
}

async function save() {
  error.value = ''
  saving.value = true
  try {
    if (chosen.value) await invoke('assign_address', { port: app.port, name: name.value, domain: domain.value })
    else await invoke('release_address', { port: app.port })
    await refresh()
  }
  catch (failure) {
    error.value = errorText(failure)
  }
  finally {
    saving.value = false
  }
}

onMounted(async () => {
  await refreshAccounts()
  restore()
})
</script>

<template>
  <form v-if="domains.length" class="flex flex-wrap items-end gap-3" @submit.prevent="save">
    <UFormField v-if="domain !== RANDOM" :label="t('address.name')">
      <UInput v-model="name" :placeholder="t('address.placeholder')" autocapitalize="off" spellcheck="false" class="w-44 font-mono" />
    </UFormField>
    <UFormField :label="t('address.domain')">
      <USelect v-model="domain" :items="options" class="w-64" />
    </UFormField>
    <UButton v-if="changed" type="submit" :loading="saving" :label="t('address.save')" />
    <p v-if="error" role="alert" class="w-full text-error">{{ error }}</p>
  </form>
  <p v-else class="text-toned">
    {{ t('address.noAccounts') }}
    <NuxtLink to="/providers" class="font-medium text-primary underline underline-offset-4">{{ t('address.connect') }}</NuxtLink>
  </p>
</template>
