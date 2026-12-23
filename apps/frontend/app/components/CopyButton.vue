<script setup lang="ts">
const { text } = defineProps<{ text: string, label: string }>()
const { t } = useI18n()
const toast = useToast()
const copied = ref(false)

/** The Clipboard API only exists over HTTPS or localhost, and portals are often opened by IP. */
function copyWithSelection() {
  const field = document.createElement('textarea')
  field.value = text
  document.body.append(field)
  field.select()
  const done = document.execCommand('copy')
  field.remove()
  return done
}

async function copy() {
  try {
    if (navigator.clipboard) await navigator.clipboard.writeText(text)
    else if (!copyWithSelection()) throw new Error('copy')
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
