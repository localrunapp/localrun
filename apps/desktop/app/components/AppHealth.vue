<script setup lang="ts">
const { app } = defineProps<{ app: App }>()
const { t, locale } = useI18n()

const now = ref(Date.now())
let timer: ReturnType<typeof setInterval>
onMounted(() => { timer = setInterval(() => { now.value = Date.now() }, 1000) })
onBeforeUnmount(() => clearInterval(timer))
const age = (at: number) => formatDuration(now.value - at, locale.value)

const failing = computed(() => fails(app.health))
const icon = computed(() => {
  if (!app.health) return 'i-lucide-loader-circle'
  if (failing.value) return 'i-lucide-triangle-alert'
  return app.health === 'works' ? 'i-lucide-check' : 'i-lucide-minus'
})
const status = computed(() => failing.value ? t(`error.${app.health}`) : t(`health.${app.health ?? 'checking'}`))
const times = computed(() => [
  app.published_at && t('health.since', { time: age(app.published_at) }),
  app.closes_at && t('health.closes', { time: formatDuration(app.closes_at - now.value, locale.value) }),
].filter(Boolean))
const checked = computed(() => app.checked_at ? t('health.checked', { time: age(app.checked_at) }) : undefined)
</script>

<template>
  <p class="flex items-start gap-1.5 text-sm" :title="checked">
    <UIcon :name="icon" class="mt-0.5 size-4 shrink-0" :class="[failing && 'text-internet-error', !app.health && 'motion-safe:animate-spin']" />
    <span class="flex min-w-0 flex-wrap gap-x-2">
      <span role="status" :class="failing ? 'font-bold text-internet-error' : 'font-medium'">{{ status }}</span>
      <span v-for="(time, index) in times" :key="index" class="text-internet-soft">{{ time }}</span>
    </span>
  </p>
</template>
