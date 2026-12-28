<script setup lang="ts">
import { en, es } from '@nuxt/ui/locale'

const { locale } = useI18n()
useHead({ htmlAttrs: { lang: locale } })
</script>

<template>
  <UApp :locale="locale === 'es' ? es : en" :toaster="{ position: 'bottom-right' }">
    <NuxtLayout>
      <NuxtPage />
    </NuxtLayout>
  </UApp>
</template>
