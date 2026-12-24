<script setup lang="ts">
const copy = useSiteCopy()
const copied = ref(false)

async function copyCommands() {
  await navigator.clipboard.writeText(INSTALL_COMMANDS.join('\n'))
  copied.value = true
  setTimeout(() => (copied.value = false), 2000)
}
</script>

<template>
  <div class="relative rounded-lg bg-(--ink) text-zinc-100 ring-1 ring-zinc-800">
    <pre class="overflow-x-auto p-4 font-mono text-[13px] leading-6"><code><span
      v-for="command in INSTALL_COMMANDS"
      :key="command"
      class="block"
    >{{ command }}</span></code></pre>
    <button
      type="button"
      class="absolute bottom-2 right-2 rounded-md bg-zinc-800 px-3 py-1.5 text-xs font-medium text-zinc-100 hover:bg-zinc-700 focus-visible:outline-2 focus-visible:outline-(--color-signal-400)"
      @click="copyCommands"
    >
      <span aria-live="polite">{{ copied ? copy.copied : copy.copy }}</span>
    </button>
  </div>
</template>
