<script setup lang="ts">
import { getVersion } from '@tauri-apps/api/app'
import { invoke } from '@tauri-apps/api/core'
import type { Language } from '~/composables/usePreferences'

type Theme = 'system' | 'light' | 'dark'

const { t, locales } = useI18n()
const colorMode = useColorMode()
const { language, setLanguage } = usePreferences()
const toast = useToast()

interface Awake {
  enabled: boolean
  active: boolean
  error: string | null
}

const opensAtLogin = ref(false)
const awake = ref<Awake>()
const version = ref('')

const theme = computed({
  get: () => colorMode.preference as Theme,
  set: (value) => { colorMode.preference = value },
})
const themes = computed(() => (['system', 'light', 'dark'] as const).map(value => ({ value, label: t(`settings.${value}`) })))
const languages = computed(() => locales.value.map(({ code, name }) => ({ value: code as Language, label: name ?? code })))

async function changeOpensAtLogin(enabled: boolean) {
  try {
    await invoke('set_opens_at_login', { enabled })
  }
  catch (error) {
    toast.add({ title: t('settings.loginFailed'), description: String(error), color: 'error' })
  }
  opensAtLogin.value = await invoke('opens_at_login')
}

async function changeKeepsAwake(enabled: boolean) {
  try {
    awake.value = await invoke<Awake>('set_keeps_awake', { enabled })
  }
  catch (error) {
    toast.add({ title: t('settings.loginFailed'), description: String(error), color: 'error' })
  }
}

async function readAwake() {
  if (!document.hidden) awake.value = await invoke<Awake>('keeps_awake')
}
let timer: ReturnType<typeof setInterval>
onBeforeUnmount(() => clearInterval(timer))

onMounted(() => {
  readAwake()
  timer = setInterval(readAwake, 2000)
})
onMounted(async () => {
  [opensAtLogin.value, version.value] = await Promise.all([
    invoke<boolean>('opens_at_login'),
    getVersion(),
  ])
})
</script>

<template>
  <div class="flex h-full flex-col">
    <h1 class="px-6 pb-5 pt-8 text-2xl font-bold tracking-tight text-highlighted" data-tauri-drag-region>{{ t('nav.settings') }}</h1>
    <div class="min-h-0 flex-1 overflow-y-auto border-t border-accented px-6">
      <section class="grid max-w-3xl grid-cols-[11rem_1fr] gap-6 border-b border-accented py-7">
        <h2 class="font-bold text-highlighted">{{ t('settings.general') }}</h2>
        <div class="space-y-5">
          <USwitch
            :model-value="opensAtLogin" :label="t('settings.login')" :description="t('settings.loginText')"
            @update:model-value="changeOpensAtLogin"
          />
          <div>
            <USwitch
              :model-value="awake?.enabled ?? false" :label="t('settings.awake')" :description="t('settings.awakeText')"
              @update:model-value="changeKeepsAwake"
            />
            <p v-if="awake?.error" role="alert" class="ml-11 mt-1 text-sm text-error [overflow-wrap:anywhere]">{{ t('settings.awakeFailed') }} {{ awake.error }}</p>
            <p v-else-if="awake?.enabled" class="ml-11 mt-1 text-sm text-primary">{{ awake.active ? t('settings.awakeNow') : t('settings.awakeLater') }}</p>
          </div>
          <div class="flex gap-4">
            <UFormField :label="t('settings.theme')">
              <USelect v-model="theme" :items="themes" class="w-48" />
            </UFormField>
            <UFormField :label="t('settings.language')">
              <USelect :model-value="language" :items="languages" class="w-48" @update:model-value="setLanguage" />
            </UFormField>
          </div>
        </div>
      </section>
      <section class="grid max-w-3xl grid-cols-[11rem_1fr] gap-6 py-7">
        <h2 class="font-bold text-highlighted">{{ t('settings.version') }}</h2>
        <p class="font-mono text-toned" data-selectable>{{ version }}</p>
      </section>
    </div>
  </div>
</template>
