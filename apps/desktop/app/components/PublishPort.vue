<script setup lang="ts">
const { t } = useI18n()
const errorText = useErrorText()
const { apps, publish, failures } = useApps()

const open = ref(false)
const port = ref('')
const busy = ref(false)
const error = ref('')

async function submit() {
  const number = Number(port.value)
  if (!Number.isInteger(number) || number < 1 || number > 65535) {
    error.value = t('port.invalid')
    return
  }
  if (apps.value?.some(app => app.port === number && app.visibility !== 'private')) {
    error.value = t('port.used')
    return
  }
  error.value = ''
  busy.value = true
  const done = await publish(number)
  busy.value = false
  if (done) {
    open.value = false
    port.value = ''
  }
  else {
    error.value = errorText(failures.value[number] ?? '')
  }
}
</script>

<template>
  <UModal v-model:open="open" :title="t('port.title')" :description="t('port.text')">
    <UButton class="bg-on-internet text-white hover:bg-on-internet/85 active:bg-on-internet/85 focus-visible:outline-on-internet" icon="i-lucide-plus" :label="t('port.action')" />
    <template #body>
      <form @submit.prevent="submit">
        <UFormField :label="t('port.label')" :error="error || undefined">
          <UInput v-model="port" autofocus inputmode="numeric" maxlength="5" placeholder="3000" size="lg" class="w-40 font-mono" />
        </UFormField>
        <UButton type="submit" class="mt-4" :loading="busy" :label="busy ? t('app.opening') : t('details.publish')" />
      </form>
    </template>
  </UModal>
</template>
