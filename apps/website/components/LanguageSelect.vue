<script setup lang="ts">
const { locale, locales, switchLocalePath } = useDocusI18n()
const others = computed(() => locales.filter(item => item.code !== locale.value))
</script>

<template>
  <UButton
    v-for="item in others"
    :key="item.code"
    :to="switchLocalePath(item.code)"
    :lang="item.code"
    :aria-label="item.name"
    color="neutral"
    variant="ghost"
    class="uppercase"
  >
    {{ item.code }}
  </UButton>
</template>
