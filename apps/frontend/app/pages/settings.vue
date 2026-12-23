<script setup lang="ts">
interface UpdateCheck { has_update: boolean, current_version?: string, latest_version?: string, release_url?: string, error?: string }

const DOCS_URL = 'https://github.com/localrunapp/localrun/blob/main/apps/website/content'
const UPDATE_COMMAND = 'git pull && docker compose up -d --build'

const { t, locale, locales, setLocale } = useI18n()
const colorMode = useColorMode()
const api = useApi()
useHead({ title: () => t('nav.settings') })

const themes = computed(() => [
  { value: 'system', label: t('settings.system') },
  { value: 'light', label: t('settings.light') },
  { value: 'dark', label: t('settings.dark') },
])
const languages = computed(() => locales.value.map(({ code, name }) => ({ value: code, label: name! })))
const language = computed({ get: () => locale.value, set: value => setLocale(value) })

const providers = computed(() => [
  { name: 'Cloudflare', note: t('settings.cloudflare'), ready: true },
  { name: 'Pinggy', note: t('settings.pinggy'), ready: true },
  { name: t('settings.domainName'), note: t('settings.domain'), ready: false },
  { name: 'ngrok', note: t('settings.ngrok'), ready: false },
])

const version = ref<UpdateCheck>()
onMounted(async () => {
  version.value = await api<UpdateCheck>('/v1/update/check').catch(error => ({ has_update: false, error: errorMessage(error) }))
})
const versionText = computed(() => {
  if (!version.value) return t('settings.checking')
  if (version.value.error) return t('settings.checkFailed')
  return version.value.has_update
    ? t('settings.newVersion', { version: version.value.latest_version! })
    : t('settings.upToDate')
})
</script>

<template>
  <PageShell :title="t('nav.settings')">
    <div class="max-w-4xl">
      <section class="grid gap-4 border-t-2 border-accented py-8 md:grid-cols-[14rem_1fr]">
        <h2 class="text-xl font-bold text-highlighted">{{ t('settings.appearance') }}</h2>
        <div class="grid max-w-md gap-4 sm:grid-cols-2">
          <UFormField :label="t('settings.theme')"><USelect v-model="colorMode.preference" size="lg" :items="themes" class="w-full" /></UFormField>
          <UFormField :label="t('nav.language')"><USelect v-model="language" size="lg" :items="languages" class="w-full" /></UFormField>
        </div>
      </section>

      <section class="grid gap-4 border-t-2 border-accented py-8 md:grid-cols-[14rem_1fr]">
        <h2 class="text-xl font-bold text-highlighted">{{ t('settings.providers') }}</h2>
        <ul class="grid gap-5">
          <li v-for="provider in providers" :key="provider.name">
            <p class="font-bold" :class="provider.ready ? 'text-highlighted' : 'text-toned'">
              {{ provider.name }}<span class="ml-2 font-normal text-toned">{{ provider.ready ? t('settings.ready') : t('settings.notYet') }}</span>
            </p>
            <p class="max-w-prose text-toned">{{ provider.note }}</p>
          </li>
        </ul>
      </section>

      <section class="grid gap-4 border-t-2 border-accented py-8 md:grid-cols-[14rem_1fr]">
        <h2 class="text-xl font-bold text-highlighted">{{ t('settings.version') }}</h2>
        <div>
          <p class="text-highlighted" role="status">
            <span v-if="version?.current_version" class="mr-2 font-mono font-medium">{{ version.current_version }}</span>{{ versionText }}
            <ULink v-if="version?.has_update" :to="version.release_url" target="_blank" class="ml-2 text-primary underline underline-offset-4">{{ t('settings.releaseNotes') }}</ULink>
          </p>
          <template v-if="version?.has_update">
            <p class="mt-3 text-toned">{{ t('settings.howToUpdate') }}</p>
            <div class="mt-2 flex max-w-xl items-center rounded-md bg-zinc-950 text-white">
              <code class="min-w-0 flex-1 p-3 font-mono text-sm">{{ UPDATE_COMMAND }}</code>
              <CopyButton :text="UPDATE_COMMAND" :label="t('copy.command')" class="mr-1 text-white hover:bg-white/15" />
            </div>
          </template>
        </div>
      </section>

      <section class="grid gap-4 border-t-2 border-accented py-8 md:grid-cols-[14rem_1fr]">
        <h2 class="text-xl font-bold text-highlighted">{{ t('settings.account') }}</h2>
        <ul class="grid justify-items-start gap-3">
          <li><ULink to="/reset-password" class="text-primary underline underline-offset-4">{{ t('settings.changePassword') }}</ULink></li>
          <li><ULink :to="`${DOCS_URL}/${locale}`" target="_blank" class="text-primary underline underline-offset-4">{{ t('settings.docs') }}</ULink></li>
        </ul>
      </section>
    </div>
  </PageShell>
</template>
