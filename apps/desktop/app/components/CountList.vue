<script setup lang="ts">
const { items } = defineProps<{ title: string, items: { label: string, requests: number }[], mono?: boolean }>()
const { n } = useI18n()
const highest = computed(() => Math.max(...items.map(item => item.requests)))
</script>

<template>
  <section>
    <h3 class="font-bold text-highlighted">{{ title }}</h3>
    <ul class="mt-2 space-y-2 text-sm">
      <li v-for="item in items" :key="item.label">
        <div class="flex justify-between gap-3">
          <span class="truncate text-default" :class="{ 'font-mono': mono }" :title="item.label">{{ item.label }}</span>
          <span class="tabular-nums text-highlighted">{{ n(item.requests) }}</span>
        </div>
        <div class="mt-1 h-1 rounded-r-sm bg-primary" :style="{ width: `max(3px, ${item.requests / highest * 100}%)` }" aria-hidden="true" />
      </li>
    </ul>
  </section>
</template>
