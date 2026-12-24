<script setup lang="ts">
const { t } = useI18n()
const { events } = useApps()
</script>

<template>
  <div class="flex h-full flex-col">
    <h1 class="px-6 pb-5 pt-8 text-2xl font-bold tracking-tight text-highlighted" data-tauri-drag-region>{{ t('nav.activity') }}</h1>
    <div class="min-h-0 flex-1 overflow-y-auto border-t border-accented px-6 py-2">
      <EventList v-if="events.length" :events="events" />
      <p v-else class="py-8 text-toned">{{ t('activity.empty') }}</p>
    </div>
  </div>
</template>
