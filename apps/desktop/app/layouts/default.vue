<script setup lang="ts">
const { t } = useI18n()
const route = useRoute()
const { published } = useApps()
useRefresh()

const isCurrent = (path: string) => route.path === path || (path === '/' && route.path.startsWith('/apps/'))
const items = computed(() => [
  { to: '/', label: t('nav.apps'), icon: 'i-lucide-layout-list', count: published.value.length },
  { to: '/traffic', label: t('nav.traffic'), icon: 'i-lucide-chart-column' },
  { to: '/activity', label: t('nav.activity'), icon: 'i-lucide-history' },
  { to: '/providers', label: t('nav.providers'), icon: 'i-lucide-globe' },
  { to: '/mcp', label: 'MCP', icon: 'i-lucide-bot' },
  { to: '/settings', label: t('nav.settings'), icon: 'i-lucide-settings' },
])
</script>

<template>
  <div class="grid h-full grid-cols-[13rem_minmax(0,1fr)]">
    <aside class="flex flex-col bg-sidebar" data-tauri-drag-region>
      <!-- Room for the window buttons of macOS -->
      <div class="px-5 pb-6 pt-14" data-tauri-drag-region>
        <BrandMark class="pointer-events-none" />
      </div>
      <nav class="flex flex-col gap-1 px-3">
        <NuxtLink
          v-for="item in items" :key="item.to" :to="item.to" draggable="false"
          class="flex items-center gap-3 rounded-md px-3 py-2 font-medium text-toned hover:bg-accented focus-visible:outline-2 focus-visible:outline-primary"
          :class="{ 'bg-inverted! text-inverted!': isCurrent(item.to) }"
        >
          <UIcon :name="item.icon" class="size-5" />
          {{ item.label }}
          <span v-if="item.count" class="ml-auto rounded-sm bg-internet px-1.5 text-sm tabular-nums text-on-internet" :aria-label="t('apps.public', item.count)">{{ item.count }}</span>
        </NuxtLink>
      </nav>
    </aside>
    <main class="relative min-h-0">
      <slot />
    </main>
    <ApprovalDialog />
  </div>
</template>
