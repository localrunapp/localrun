<template>
  <div class="max-w-6xl py-10 px-4 sm:px-6 lg:px-8 mx-auto">
    <!-- Heading -->
    <div class="mb-8 md:mb-16 max-w-xl mx-auto text-center">
      <p class="mb-2 font-mono text-sm text-gray-500 dark:text-gray-400">
        {{ title }}
      </p>
      <h2 class="font-semibold text-2xl md:text-3xl text-gray-800 dark:text-gray-200">
        {{ subtitle }}
      </h2>
    </div>
    <!-- End Heading -->

    <!-- Grid -->
    <div class="grid grid-cols-2 md:grid-cols-3 gap-8 sm:gap-x-10 md:gap-y-12 lg:gap-x-16">
      <!-- Icon Block -->
      <div v-for="(feature, index) in features" :key="index">
        <UIcon :name="feature.icon" class="shrink-0 size-8 mb-5 text-gray-800 dark:text-gray-200" />
        <h4 class="font-medium text-gray-800 dark:text-gray-200">
          {{ feature.title }}
        </h4>
        <div class="mt-2">
          <p class="text-sm text-gray-500 dark:text-gray-500">
            {{ feature.description }}
          </p>
        </div>
      </div>
      <!-- End Icon Block -->
    </div>
    <!-- End Grid -->
  </div>
</template>

<script setup lang="ts">
defineProps({
  title: {
    type: String,
    required: true
  },
  subtitle: {
    type: String,
    required: true
  },
  features: {
    type: Array,
    required: true
  }
})
</script>
