<script setup lang="ts">
/** Protocol and provider, with what the provider asks for that protocol. */
const way = defineModel<Way>({ required: true })
const { t } = useI18n()
const { offerOf, refresh } = useWays()
onMounted(refresh)

const protocols = PROTOCOLS.map(value => ({ value, label: value.toUpperCase() }))
const providers = computed(() => (Object.keys(PROVIDERS) as Provider[]).map((value) => {
  const plan = offerOf(value, way.value.protocol)?.plan
  return { value, label: plan ? `${PROVIDERS[value]} · ${t(`plan.${plan}`)}` : PROVIDERS[value] }
}))

const protocol = computed({
  get: () => way.value.protocol,
  set: (chosen) => {
    const works = offerOf(way.value.provider, chosen)?.plan !== 'unavailable'
    const other = (Object.keys(PROVIDERS) as Provider[]).find((provider) => {
      const offer = offerOf(provider, chosen)
      return offer && offer.plan !== 'unavailable' && offer.missing !== 'account'
    })
    way.value = { protocol: chosen, provider: works ? way.value.provider : other ?? way.value.provider, address: null }
  },
})
const provider = computed({
  get: () => way.value.provider,
  set: chosen => way.value = { ...way.value, provider: chosen, address: null },
})
const address = computed({
  get: () => way.value.address ?? '',
  set: text => way.value = { ...way.value, address: text.trim() || null },
})
</script>

<template>
  <UFormField :label="t('way.protocol')">
    <USelect v-model="protocol" :items="protocols" class="w-24" />
  </UFormField>
  <UFormField :label="t('way.provider')">
    <USelect v-model="provider" :items="providers" class="w-72" />
  </UFormField>
  <UFormField v-if="way.provider === 'ngrok' && way.protocol !== 'udp'" :label="t('way.address')">
    <UInput v-model="address" :placeholder="way.protocol === 'tcp' ? '1.tcp.ngrok.io:12345' : t('way.addressPlaceholder')" autocapitalize="off" spellcheck="false" class="w-64 font-mono" />
  </UFormField>
</template>
