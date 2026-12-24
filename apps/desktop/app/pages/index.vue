<script setup lang="ts">
const { t } = useI18n()
const { apps, published } = useApps()

const search = ref('')
const selectedPort = ref<number>()

const shown = computed(() => {
  const text = search.value.trim().toLowerCase()
  return (apps.value ?? []).filter(app => `${app.name} ${app.port} ${app.runs_on}`.toLowerCase().includes(text))
})
const selected = computed(() => apps.value?.find(app => app.port === selectedPort.value))
</script>

<template>
  <div class="split flex h-full flex-col">
    <header class="grid grid-cols-2" data-tauri-drag-region>
      <div class="flex items-center gap-5 px-6 pb-5 pt-8" data-tauri-drag-region>
        <h1 class="pointer-events-none text-2xl font-bold tracking-tight text-highlighted">{{ t('nav.apps') }}</h1>
        <UInput v-model="search" icon="i-lucide-search" :placeholder="t('apps.search')" :aria-label="t('apps.search')" class="min-w-0 max-w-64 flex-1" />
      </div>
      <div class="flex items-center justify-between gap-4 px-6 pb-5 pt-8 text-on-internet" data-tauri-drag-region>
        <p class="pointer-events-none text-lg font-bold">{{ published.length ? t('apps.public', published.length) : t('apps.nothingPublic') }}</p>
        <PublishPort />
      </div>
    </header>

    <div class="min-h-0 flex-1 overflow-y-auto">
      <ul v-if="shown.length">
        <AppRow v-for="app in shown" :key="app.port" :app="app" @select="selectedPort = app.port" />
      </ul>
      <div v-else-if="apps" class="w-1/2 border-t border-accented px-6 py-10">
        <p class="text-lg font-bold text-highlighted">{{ search ? t('apps.noMatch') : t('apps.empty') }}</p>
        <p v-if="!search" class="mt-1 text-toned">{{ t('apps.emptyText') }}</p>
      </div>
    </div>

    <AppDetails v-if="selected" :key="selected.port" :app="selected" @close="selectedPort = undefined" />
  </div>
</template>
