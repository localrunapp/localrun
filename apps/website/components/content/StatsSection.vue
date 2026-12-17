<template>
  <div class="max-w-6xl pt-6 pb-12 px-4 sm:px-6 lg:px-8 mx-auto">
    <div class="grid grid-cols-1 sm:grid-cols-3 items-center gap-y-20 gap-x-12">
      <div
        v-for="(stat, index) in stats"
        :key="index"
        class="relative px-3 text-center last:before:hidden sm:last:before:block sm:first:before:hidden before:absolute before:top-full sm:before:top-1/2 before:start-1/2 sm:before:-start-6 before:w-px before:h-20 before:bg-gray-200 before:rotate-[60deg] sm:before:rotate-12 before:transform sm:before:-translate-y-1/2 before:-translate-x-1/2 sm:before:-translate-x-0 dark:before:bg-gray-700"
      >
        <h4 class="text-3xl sm:text-4xl font-semibold text-gray-800 dark:text-white">
          {{ stat.value }}
        </h4>
        <p class="mt-1 text-gray-500 dark:text-gray-400">
          {{ stat.label }}
        </p>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
defineProps({
  stats: {
    type: Array,
    required: true
  }
})
</script>
