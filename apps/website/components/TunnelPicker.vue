<script setup lang="ts">
const copy = useSiteCopy()
const selected = ref(0)
const option = computed(() => copy.value.picker.options[selected.value]!)
</script>

<template>
  <div>
    <div role="group" :aria-label="copy.picker.label" class="flex flex-wrap gap-2">
      <button
        v-for="(item, index) in copy.picker.options"
        :key="item.id"
        type="button"
        :aria-pressed="index === selected"
        class="rounded-full px-4 py-2 text-sm font-medium transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
        :class="index === selected ? 'bg-inverted text-inverted' : 'text-toned ring-1 ring-inset ring-accented hover:bg-elevated'"
        @click="selected = index"
      >
        {{ item.name }}
      </button>
    </div>

    <div class="mt-6 flex flex-col md:flex-row md:items-center">
      <div class="shrink-0">
        <p class="text-sm text-muted">{{ copy.picker.yourApp }}</p>
        <p class="mt-1 font-mono text-lg text-highlighted md:text-xl">localhost:3000</p>
      </div>
      <div class="wire hidden h-10 min-w-12 flex-1 md:mx-6 md:mt-6 md:block" aria-hidden="true" />
      <div class="wire-down my-2 ml-3 h-10 w-0.5 md:hidden" aria-hidden="true" />
      <div class="min-w-0 md:max-w-[60%]" aria-live="polite">
        <p class="text-sm text-muted">{{ copy.picker.publicAddress }}</p>
        <p class="mt-1 font-mono text-lg text-primary [overflow-wrap:anywhere] md:text-xl">{{ option.address }}</p>
      </div>
    </div>

    <dl class="mt-8 grid gap-x-8 gap-y-3 border-t border-default pt-5 sm:grid-cols-3">
      <div v-for="[term, value] in option.facts" :key="term" class="flex justify-between gap-4 sm:block">
        <dt class="text-sm text-muted">{{ term }}</dt>
        <dd class="text-right font-medium text-highlighted sm:text-left">{{ value }}</dd>
      </div>
    </dl>
  </div>
</template>
