<script setup lang="ts">
definePageMeta({ layout: 'access' })
const { t } = useI18n()
useHead({ title: () => t('offline.title') })
</script>

<template>
  <div>
    <h1 class="text-4xl font-bold tracking-tight text-highlighted">{{ t('offline.title') }}</h1>
    <p class="mt-3 text-lg text-toned">{{ t('offline.note') }}</p>
    <code class="mt-6 block rounded-md bg-zinc-950 p-4 font-mono text-sm text-white">docker compose logs --tail 50 portal</code>
    <UButton size="xl" class="mt-6 font-bold" to="/" external>{{ t('offline.retry') }}</UButton>
  </div>
</template>
