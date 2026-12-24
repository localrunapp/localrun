<script setup lang="ts">
import { getVersion } from '@tauri-apps/api/app'
import { invoke } from '@tauri-apps/api/core'
import type { Language } from '~/composables/usePreferences'

type Theme = 'system' | 'light' | 'dark'

const INSTALL_COMMAND = 'brew install cloudflared'

const { t, locales } = useI18n()
const colorMode = useColorMode()
const { language, setLanguage } = usePreferences()
const toast = useToast()

const opensAtLogin = ref(false)
const version = ref('')
const cloudflared = ref<{ path: string, version: string | null } | null>()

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

onMounted(async () => {
  [opensAtLogin.value, cloudflared.value, version.value] = await Promise.all([
    invoke<boolean>('opens_at_login'),
    invoke<{ path: string, version: string | null } | null>('cloudflared'),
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
      <section class="grid max-w-3xl grid-cols-[11rem_1fr] gap-6 border-b border-accented py-7">
        <h2 class="font-bold text-highlighted">Cloudflare</h2>
        <div v-if="cloudflared">
          <p class="text-highlighted">{{ t('settings.ready') }}</p>
          <p class="mt-1 font-mono text-sm text-toned" data-selectable>{{ cloudflared.path }} {{ cloudflared.version }}</p>
        </div>
        <div v-else-if="cloudflared === null">
          <p class="text-highlighted">{{ t('settings.missing') }}</p>
          <div class="mt-3 flex max-w-md items-center justify-between rounded-md bg-[#2e3035] py-1 pl-4 pr-1 text-white">
            <code class="text-sm">{{ INSTALL_COMMAND }}</code>
            <CopyButton :text="INSTALL_COMMAND" :label="t('settings.copyCommand')" class="text-white hover:bg-white/15" />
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
