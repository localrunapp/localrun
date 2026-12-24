<script setup lang="ts">
const { tunnel } = defineProps<{ tunnel: Tunnel }>()
defineEmits<{ edit: [] }>()

const PINGGY_MINUTES = 60

const { t } = useI18n()
const { busy, failures, start, stop } = useTunnels()
const { machines } = useMachines()
const now = useNow()

const state = computed(() => busy.value[tunnel.id] ?? (tunnel.status === 'running' && tunnel.public_url ? 'live' : 'closed'))
const live = computed(() => state.value === 'live')
const failure = computed(() => failures.value[tunnel.id] ?? (tunnel.status === 'error' ? t('tunnel.stoppedByError') : ''))
const machine = computed(() => machines.value.find(item => item.id === tunnel.server_id && !item.is_local))
const address = computed(() => tunnel.public_url?.replace(/^https?:\/\//, '') ?? '')
const provider = computed(() => ({ cloudflare: 'Cloudflare', pinggy: 'Pinggy' })[tunnel.provider_key] ?? tunnel.provider_key)

/** Free Pinggy tunnels change their address after an hour, without telling LocalRun. */
const minutesLeft = computed(() => {
  if (!live.value || tunnel.provider_key !== 'pinggy' || !tunnel.started_at) return undefined
  const startedAt = Date.parse(`${tunnel.started_at.replace(/Z$/, '')}Z`)
  const elapsed = Math.max(0, now.value - startedAt) / 60000
  return Math.max(0, Math.ceil(PINGGY_MINUTES - elapsed))
})

const actionClass = 'text-on-internet hover:bg-on-internet/10 active:bg-on-internet/15 focus-visible:ring-on-internet'
</script>

<template>
  <li class="grid lg:grid-cols-2">
    <div class="flex min-h-24 items-center border-t-2 border-accented px-4 py-4 sm:px-6">
      <USwitch
        size="lg"
        :model-value="state === 'live' || state === 'opening'"
        :loading="state === 'opening' || state === 'closing'"
        :aria-label="t('tunnel.toggle', { name: tunnel.name })"
        @update:model-value="value => value ? start(tunnel.id) : stop(tunnel.id)"
      />
      <button
        type="button"
        class="group ml-4 min-w-0 text-left focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-primary"
        :aria-label="t('tunnel.edit', { name: tunnel.name })"
        @click="$emit('edit')"
      >
        <span class="block truncate text-lg font-bold text-highlighted group-hover:underline group-hover:decoration-2 group-hover:underline-offset-4">{{ tunnel.name }}</span>
        <span class="block truncate font-mono text-toned">{{ tunnelTarget(tunnel) }}<template v-if="machine"> · {{ machine.name }}</template></span>
      </button>
      <div
        class="wire ml-6 hidden min-w-8 flex-1 lg:-mr-6 lg:block"
        :class="state === 'closed' ? 'text-(--ui-border-accented)' : 'text-primary'"
        :data-live="live || state === 'opening'"
        aria-hidden="true"
      />
    </div>

    <div
      class="flex items-center border-internet px-4 py-4 sm:px-6 lg:min-h-24 lg:border-t-2 lg:border-t-on-internet/15 lg:bg-transparent lg:pl-0 lg:text-on-internet"
      :class="live ? 'bg-internet text-on-internet' : 'text-toned'"
      aria-live="polite"
    >
      <div v-if="state !== 'closed'" class="wire hidden w-10 shrink-0 lg:block" :class="{ 'opacity-40': !live }" data-live="true" aria-hidden="true" />

      <template v-if="live">
        <div class="min-w-0 flex-1 lg:pl-4">
          <a
            :href="tunnel.public_url!" target="_blank" rel="noopener"
            class="font-mono text-lg font-medium lg:text-base 2xl:text-lg underline-offset-4 [overflow-wrap:anywhere] hover:underline focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-on-internet"
          >{{ address }}</a>
          <p class="mt-0.5 flex flex-wrap gap-x-3 text-internet-soft">
            <span>{{ provider }}</span>
            <span v-if="tunnel.tunnel_password" class="inline-flex items-center gap-1.5">
              <UIcon name="i-lucide-lock" class="size-4" />{{ t('tunnel.protected') }}
            </span>
            <span v-if="minutesLeft">{{ t('tunnel.minutesLeft', { count: minutesLeft }) }}</span>
            <strong v-else-if="minutesLeft === 0" class="text-on-internet">{{ t('tunnel.expired') }}</strong>
          </p>
        </div>
        <div class="ml-2 flex shrink-0">
          <CopyButton :text="tunnel.public_url!" :label="t('tunnel.copy')" size="lg" :class="actionClass" />
          <UPopover>
            <UButton color="neutral" variant="ghost" size="lg" icon="i-lucide-qr-code" :aria-label="t('tunnel.qr')" :class="actionClass" />
            <template #content>
              <QrCode :text="tunnel.public_url!" :label="t('tunnel.qrLabel', { address })" class="m-3" />
            </template>
          </UPopover>
        </div>
      </template>
      <p v-else-if="state === 'opening'" class="lg:pl-4">{{ t('tunnel.opening') }}</p>
      <p v-else-if="state === 'closing'" class="lg:pl-4">{{ t('tunnel.closing') }}</p>
      <div v-else-if="failure" class="min-w-0 lg:pl-6">
        <p class="flex items-center gap-2 font-bold text-error lg:text-on-internet">
          <UIcon name="i-lucide-triangle-alert" class="size-5 shrink-0" />{{ t('tunnel.failed') }}
        </p>
        <p class="line-clamp-3 [overflow-wrap:anywhere] lg:text-internet-soft">{{ failure }}</p>
      </div>
      <p v-else class="lg:pl-6 lg:text-internet-soft">{{ t('tunnel.closed') }}</p>
    </div>
  </li>
</template>
