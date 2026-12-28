<script setup lang="ts">
/** `shown` replaces on the screen a text that holds a secret. */
defineProps<{ text: string, shown?: string }>()
const { t } = useI18n()
</script>

<template>
  <div class="flex items-start rounded-md bg-ink text-white">
    <pre class="min-w-0 flex-1 overflow-x-auto py-2.5 pl-4 font-mono text-sm" data-selectable>{{ shown ?? text }}</pre>
    <CopyButton :text="text" :label="t('copy.code')" class="m-1 text-white hover:bg-white/15" />
  </div>
</template>
