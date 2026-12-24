<script setup lang="ts">
const REFRESH_INTERVAL = 10000

const { t } = useI18n()
const { tunnels, loaded, live, busy, refresh, sync } = useTunnels()
const machines = useMachines()

useHead({ title: () => t('nav.tunnels') })

const editingId = ref('')
const editing = computed(() => tunnels.value.find(tunnel => tunnel.id === editingId.value))
const unreachable = ref(false)

async function load(action: () => Promise<unknown>) {
  try {
    await action()
    unreachable.value = false
  }
  catch {
    unreachable.value = true
  }
}

let timer: ReturnType<typeof setInterval>
onMounted(async () => {
  machines.refresh().catch(() => {})
  await load(refresh)
  await load(sync)
  timer = setInterval(() => {
    if (!document.hidden && !Object.keys(busy.value).length) load(refresh)
  }, REFRESH_INTERVAL)
})
onBeforeUnmount(() => clearInterval(timer))
</script>

<template>
  <div>
    <h1 class="sr-only">{{ t('nav.tunnels') }}</h1>
    <TunnelComposer />

    <p v-if="unreachable" role="alert" class="px-4 pb-4 font-medium text-error sm:px-6 lg:w-1/2">{{ t('tunnels.unreachable') }}</p>

    <template v-if="tunnels.length">
      <div class="grid lg:grid-cols-2">
        <h2 class="px-4 pb-3 pt-8 text-xl font-bold text-highlighted sm:px-6 lg:pt-0">{{ t('tunnels.yourApps') }}</h2>
        <p class="hidden pb-3 text-xl font-bold text-on-internet lg:block lg:pl-14">{{ t('tunnels.live', live.length) }}</p>
      </div>
      <ul class="pb-16">
        <TunnelRow v-for="tunnel in tunnels" :key="tunnel.id" :tunnel="tunnel" @edit="editingId = tunnel.id" />
      </ul>
    </template>
    <p v-else-if="loaded" class="max-w-md px-4 pb-16 pt-8 text-lg text-toned sm:px-6 lg:pt-0">{{ t('tunnels.empty') }}</p>

    <TunnelEditor v-if="editing" :key="editing.id" :tunnel="editing" @close="editingId = ''" />
  </div>
</template>
