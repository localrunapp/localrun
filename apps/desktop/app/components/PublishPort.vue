<script setup lang="ts">
const { t } = useI18n()
const errorText = useErrorText()
const { apps, publish, failures } = useApps()

const open = ref(false)
const port = ref('')
const way = ref<Way>({ provider: 'cloudflare', protocol: 'http', address: null })
const { offerOf } = useWays()
const ready = computed(() => {
  const offer = offerOf(way.value.provider, way.value.protocol)
  return offer?.plan !== 'unavailable' && !offer?.missing
})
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
  const done = await publish(number, way.value)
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
          <UInput v-model="port" autofocus inputmode="numeric" maxlength="5" placeholder="3000" class="w-24 font-mono" />
        </UFormField>
        <div class="mt-4 flex flex-wrap items-end gap-3">
          <WayFields v-model="way" />
        </div>
        <WayNotice :way="way" class="mt-4" />
        <UButton type="submit" class="mt-5" :loading="busy" :disabled="!ready" :label="busy ? t('app.opening') : t('details.publish')" />
      </form>
    </template>
  </UModal>
</template>
