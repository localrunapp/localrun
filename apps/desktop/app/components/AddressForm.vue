<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

const RANDOM = 'random'

const { app } = defineProps<{ app: App }>()
const emit = defineEmits<{ changed: [value: boolean] }>()
const { t } = useI18n()
const errorText = useErrorText()
const { domains, refresh: refreshAccounts } = useAccounts()
const { offerOf } = useWays()
const { refresh } = useApps()

const saved: Way = { provider: app.provider, protocol: app.protocol, address: app.provider === 'cloudflare' ? null : app.host }
const way = ref<Way>({ ...saved })
const domain = ref(RANDOM)
const name = ref('')
const saving = ref(false)
const error = ref('')

const own = computed(() => way.value.provider === 'cloudflare' && way.value.protocol === 'http')
const options = computed(() => [
  { value: RANDOM, label: t('address.random') },
  ...domains.value.map(value => ({ value, label: value })),
])
const chosen = computed(() => {
  if (!own.value) return way.value.address
  if (domain.value === RANDOM) return null
  const label = name.value.trim().toLowerCase()
  return label ? `${label}.${domain.value}` : domain.value
})
const possible = computed(() => offerOf(way.value.provider, way.value.protocol)?.plan !== 'unavailable')
const changed = computed(() => possible.value
  && (chosen.value !== app.host || way.value.provider !== saved.provider || way.value.protocol !== saved.protocol))

watch([changed, possible], () => emit('changed', changed.value || !possible.value))

function restore() {
  if (saved.provider !== 'cloudflare') return
  const current = domains.value.filter(value => app.host === value || app.host?.endsWith(`.${value}`)).sort((one, other) => other.length - one.length)[0]
  domain.value = current ?? RANDOM
  name.value = current && app.host !== current ? app.host!.slice(0, -current.length - 1) : ''
}

async function save() {
  if (!changed.value) return
  error.value = ''
  saving.value = true
  try {
    if (own.value && chosen.value) {
      await invoke('assign_address', { port: app.port, name: name.value, domain: domain.value })
    }
    else {
      if (own.value) await invoke('release_address', { port: app.port })
      await invoke('set_way', { port: app.port, way: way.value })
    }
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
  <form class="flex flex-wrap items-end gap-3" @submit.prevent="save">
    <WayFields v-model="way" />
    <template v-if="own && domains.length">
      <UFormField v-if="domain !== RANDOM" :label="t('address.name')">
        <UInput v-model="name" :placeholder="t('address.placeholder')" autocapitalize="off" spellcheck="false" class="w-44 font-mono" />
      </UFormField>
      <UFormField :label="t('address.domain')">
        <USelect v-model="domain" :items="options" class="w-64" />
      </UFormField>
    </template>
    <UButton v-if="changed" type="submit" :loading="saving" :label="t('address.save')" />
    <WayNotice :way="way" class="w-full" />
    <p v-if="own && !domains.length" class="w-full text-sm text-toned">
      {{ t('address.noAccounts') }}
      <NuxtLink to="/providers" class="font-medium text-primary underline underline-offset-4">{{ t('address.connect') }}</NuxtLink>
    </p>
    <p v-if="error" role="alert" class="w-full text-error">{{ error }}</p>
  </form>
</template>
