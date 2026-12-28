<script setup lang="ts">
import { renderSVG } from 'uqr'

const { text } = defineProps<{ text: string, label: string }>()
const image = computed(() => `data:image/svg+xml,${encodeURIComponent(renderSVG(text, { border: 2 }))}`)
</script>

<template>
  <img :src="image" :alt="label" width="208" height="208" class="size-52">
</template>
