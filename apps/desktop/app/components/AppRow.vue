<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'

const { app } = defineProps<{ app: App }>()

const { t } = useI18n()
const errorText = useErrorText()
const { failures, publish, unpublish } = useApps()

const live = computed(() => app.visibility === 'internet')
const opening = computed(() => app.visibility === 'opening')
const web = computed(() => app.protocol === 'http')
const failing = computed(() => live.value && fails(app.health))
const failure = computed(() => failures.value[app.port])
const address = computed(() => app.url?.replace('https://', '') ?? '')

const actionClass = 'text-on-internet hover:bg-on-internet/10 active:bg-on-internet/15 focus-visible:ring-on-internet'
</script>

<template>
  <li class="grid grid-cols-2">
    <div class="flex min-h-20 min-w-0 items-center border-t border-accented py-3 pl-6">
      <USwitch
        size="lg"
        :model-value="live || opening"
        :loading="opening && !app.reopening"
        :aria-label="t('app.toggle', { name: app.name })"
        @update:model-value="value => value ? publish(app.port) : unpublish(app.port)"
      />
      <NuxtLink
        :to="`/apps/${app.port}`" draggable="false"
        class="group ml-4 min-w-0 text-left focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-primary"
        :aria-label="t('app.details', { name: app.name })"
      >
        <span class="block truncate font-bold text-highlighted group-hover:underline group-hover:decoration-2 group-hover:underline-offset-4">{{ app.name }}</span>
        <span class="flex items-center gap-1.5 text-sm text-toned">
          <UIcon v-if="app.source === 'docker'" name="i-lucide-container" class="size-4 shrink-0" />
          <span class="truncate font-mono">localhost:{{ app.port }}</span>
          <span v-if="!app.running" class="shrink-0 font-medium text-error">{{ t('app.stopped') }}</span>
        </span>
      </NuxtLink>
      <div
        class="wire ml-5 min-w-6 flex-1"
        :class="failing ? 'text-error' : live || opening ? 'text-primary' : 'text-(--ui-border-accented)'"
        :data-live="(live || opening) && !failing"
        aria-hidden="true"
      />
    </div>

    <div class="flex min-w-0 items-center border-t border-on-internet/15 py-3 pr-4 text-on-internet">
      <template v-if="live">
        <div class="wire w-8 shrink-0" :class="{ 'text-internet-error': failing }" :data-live="!failing" aria-hidden="true" />
        <div class="min-w-0 flex-1 pl-4">
          <button
            v-if="web" type="button"
            class="text-left font-mono text-sm font-medium underline-offset-4 [overflow-wrap:anywhere] hover:underline focus-visible:outline-2 focus-visible:outline-on-internet"
            :aria-label="t('app.open', { address })"
            @click="invoke('open_url', { url: app.url })"
          >
            {{ address }}
          </button>
          <p v-else class="font-mono text-sm font-medium [overflow-wrap:anywhere]" data-selectable>{{ address }}</p>
          <AppHealth :app="app" class="mt-0.5" />
        </div>
        <CopyButton :text="app.url!" :label="t('app.copy')" size="lg" class="ml-2" :class="actionClass" />
        <UPopover v-if="web">
          <UButton color="neutral" variant="ghost" size="lg" icon="i-lucide-qr-code" :aria-label="t('app.qr')" :class="actionClass" />
          <template #content>
            <QrCode :text="app.url!" :label="t('app.qrLabel', { address })" class="m-3" />
          </template>
        </UPopover>
      </template>
      <template v-else-if="opening">
        <div class="wire w-8 shrink-0 opacity-40" data-live="true" aria-hidden="true" />
        <p class="pl-4" role="status">{{ app.reopening ? t('app.reopening') : t('app.opening') }}</p>
      </template>
      <p v-else-if="failure" role="alert" class="line-clamp-3 pl-6 text-sm [overflow-wrap:anywhere]">
        <strong>{{ t('app.failed') }}</strong> {{ errorText(failure) }}
      </p>
      <p v-else class="pl-6 text-internet-soft [overflow-wrap:anywhere]">{{ app.host ? t('app.privateHost', { host: app.host }) : t('app.private') }}<span v-if="app.provider !== 'cloudflare'"> · {{ app.protocol.toUpperCase() }}, {{ PROVIDERS[app.provider] }}</span></p>
    </div>
  </li>
</template>
