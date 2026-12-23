<script setup lang="ts">
const { localePath } = useDocusI18n()
const copy = useSiteCopy()
</script>

<template>
  <nav class="hidden items-center gap-1 sm:flex">
    <UButton :to="localePath('/getting-started/introduction')" color="neutral" variant="ghost">{{ copy.nav.docs }}</UButton>
    <UButton :to="localePath('/pricing')" color="neutral" variant="ghost">{{ copy.nav.pricing }}</UButton>
  </nav>
</template>
