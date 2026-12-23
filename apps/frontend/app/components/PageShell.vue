<script setup lang="ts">
defineProps<{ title: string }>()
</script>

<template>
  <div class="px-4 pb-16 pt-8 sm:px-6 lg:pt-12">
    <div class="mb-8 flex flex-wrap items-center justify-between gap-4">
      <h1 class="text-3xl font-bold tracking-tight text-highlighted sm:text-4xl">{{ title }}</h1>
      <slot name="actions" />
    </div>
    <slot />
  </div>
</template>
