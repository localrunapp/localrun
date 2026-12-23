<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

const { text } = defineProps<{ text: string, label: string }>()
const { t } = useI18n()
const toast = useToast()
const copied = ref(false)

async function copy() {
  try {
    await invoke('copy', { text })
    copied.value = true
    setTimeout(() => copied.value = false, 2000)
  }
  catch {
    toast.add({ title: t('copy.failed'), color: 'error' })
  }
}
</script>

<template>
  <UButton
    color="neutral" variant="ghost"
    :icon="copied ? 'i-lucide-check' : 'i-lucide-copy'"
    :aria-label="copied ? t('copy.done') : label"
    @click="copy"
  />
</template>
