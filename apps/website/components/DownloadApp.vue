<script setup lang="ts">
const { localePath } = useDocusI18n()
const copy = useSiteCopy()
</script>

<template>
  <div>
    <div class="flex flex-wrap gap-3">
      <UButton v-for="{ system, icon, url } in DOWNLOADS" :key="system" :to="url" external size="xl" :icon="icon">
        {{ copy.download.action }} {{ system }}
      </UButton>
    </div>
    <p class="mt-3 max-w-[56ch] text-sm text-muted">
      {{ copy.download.requirement }}
      <ULink :to="localePath('/getting-started/installation')" class="underline underline-offset-4">{{ copy.download.help }}</ULink>
      ·
      <ULink :to="RELEASE_URL" target="_blank" class="underline underline-offset-4">{{ copy.download.more }}</ULink>
    </p>
  </div>
</template>
