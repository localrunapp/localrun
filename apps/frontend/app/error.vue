<script setup lang="ts">
defineProps<{ error: { statusCode: number, message: string } }>()
const { t } = useI18n()
</script>

<template>
  <main class="mx-auto max-w-lg px-6 py-24">
    <h1 class="text-3xl font-bold text-highlighted">
      {{ error.statusCode === 404 ? t('error.notFound') : t('error.unexpected') }}
    </h1>
    <p v-if="error.statusCode !== 404" class="mt-3 font-mono text-sm text-toned">{{ error.message }}</p>
    <UButton class="mt-8" size="lg" @click="clearError({ redirect: '/' })">{{ t('error.home') }}</UButton>
  </main>
</template>
