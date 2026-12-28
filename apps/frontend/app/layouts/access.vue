<script setup lang="ts">
const { t } = useI18n()
</script>

<template>
  <div class="split grid min-h-dvh bg-machine lg:grid-cols-2">
    <main class="flex flex-col px-6 py-6 sm:px-10">
      <BrandMark />
      <div class="my-auto w-full max-w-sm py-12">
        <slot />
      </div>
    </main>
    <aside class="hidden items-center lg:flex" aria-hidden="true">
      <div class="wire flex-1 text-on-internet" data-live="true" />
      <p class="px-6 font-mono text-lg text-on-internet">{{ t('access.address') }}</p>
      <div class="wire flex-1 text-on-internet" data-live="true" />
    </aside>
  </div>
</template>
