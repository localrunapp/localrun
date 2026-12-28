<script setup lang="ts">
const { way } = defineProps<{ way: Way }>()
const { t } = useI18n()
const { offerOf } = useWays()

const offer = computed(() => offerOf(way.provider, way.protocol))
const text = computed(() => {
  if (!offer.value) return ''
  if (way.provider === 'pinggy') return t(offer.value.plan === 'paid' ? 'notice.pinggyPro' : 'notice.pinggy')
  return t(`notice.${way.provider}.${way.protocol}`)
})
const icon = computed(() => ({
  free: 'i-lucide-check',
  account: 'i-lucide-info',
  hour: 'i-lucide-clock',
  card: 'i-lucide-credit-card',
  paid: 'i-lucide-credit-card',
  unavailable: 'i-lucide-ban',
})[offer.value?.plan ?? 'free'])
</script>

<template>
  <div v-if="offer" class="text-sm">
    <p class="flex max-w-prose gap-2 text-highlighted" role="status">
      <UIcon :name="icon" class="mt-0.5 size-4 shrink-0" />
      <span>{{ text }}</span>
    </p>
    <p v-if="offer.plan !== 'unavailable' && offer.missing === 'account'" class="mt-2 pl-6">
      <NuxtLink to="/providers" class="font-medium text-primary underline underline-offset-4">{{ t('notice.connect', { name: PROVIDERS[way.provider] }) }}</NuxtLink>
    </p>
    <div v-else-if="offer.plan !== 'unavailable' && offer.missing === 'program' && way.provider === 'pinggy'" class="mt-3 pl-6">
      <p class="text-toned">{{ t('notice.pinggyProgram') }}</p>
      <CodeBlock text="npm install -g pinggy" class="mt-2 max-w-md" />
    </div>
  </div>
</template>
