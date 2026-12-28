<script setup lang="ts">
const { t } = useI18n()
const period = usePeriod()
</script>

<template>
  <div role="group" :aria-label="t('traffic.period')" class="inline-flex rounded-md border border-accented p-0.5">
    <button
      v-for="option in PERIODS" :key="option" type="button" :aria-pressed="period === option"
      class="rounded-sm px-2.5 py-1 text-sm font-medium text-toned hover:text-highlighted focus-visible:outline-2 focus-visible:outline-primary aria-pressed:bg-inverted aria-pressed:text-inverted"
      @click="period = option"
    >
      {{ t(`period.${option}`) }}
    </button>
  </div>
</template>
