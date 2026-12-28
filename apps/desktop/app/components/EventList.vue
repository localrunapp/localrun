<script setup lang="ts">
defineProps<{ events: TunnelEvent[], compact?: boolean }>()
const { t, locale } = useI18n()
const errorText = useErrorText()

const time = computed(() => new Intl.DateTimeFormat(locale.value, { hour: '2-digit', minute: '2-digit', second: '2-digit', hour12: false }))
const color = { published: 'text-primary', closed: 'text-toned', failed: 'text-error', lost: 'text-error', down: 'text-error', up: 'text-primary', reopened: 'text-primary' }
</script>

<template>
  <ul class="divide-y divide-default">
    <li v-for="event in events" :key="event.id" class="flex gap-5 py-2.5 text-sm">
      <time class="shrink-0 font-mono text-toned">{{ time.format(event.at) }}</time>
      <div class="min-w-0">
        <p>
          <strong v-if="!compact" class="text-highlighted">{{ event.app }}</strong>
          <span :class="[color[event.kind], { 'ml-2': !compact }]">{{ t(`event.${event.kind}`) }}</span>
          <span v-if="event.who === 'agent'" class="ml-2 text-toned">{{ t('event.byAgent') }}</span>
        </p>
        <p v-if="event.detail" class="font-mono text-toned [overflow-wrap:anywhere]" data-selectable>{{ errorText(event.detail) }}</p>
      </div>
    </li>
  </ul>
</template>
