<script setup lang="ts">
import '@xterm/xterm/css/xterm.css'
import { FitAddon } from '@xterm/addon-fit'
import { WebLinksAddon } from '@xterm/addon-web-links'
import { Terminal } from '@xterm/xterm'

const { t } = useI18n()
const id = String(useRoute().params.id)
const { machines, refresh } = useMachines()
const machine = computed(() => machines.value.find(item => item.id === id))
const screen = useTemplateRef('screen')
const agentOnline = ref(true)

useHead({ title: () => machine.value?.name ?? t('machines.terminal') })

const terminal = new Terminal({
  cursorBlink: true,
  fontFamily: '"JetBrains Mono", ui-monospace, monospace',
  fontSize: 14,
  theme: { background: '#09090b', foreground: '#f4f4f5', cursor: '#8391ff', selectionBackground: '#1a2aab' },
})
const fit = new FitAddon()
terminal.loadAddon(fit)
terminal.loadAddon(new WebLinksAddon())

type Message = { type: 'output' | 'terminal_output', data: string } | { type: 'status', status: string }
const { connected, send } = useSocket<Message>(`/ws/terminal/client?server_id=${id}`, (message) => {
  if (message.type !== 'status') return terminal.write(message.data)
  agentOnline.value = message.status === 'online'
  if (!agentOnline.value) return
  fit.fit()
  send({ type: 'resize', cols: terminal.cols, rows: terminal.rows })
  send({ type: 'input', data: '\f' }) // Ctrl+L: makes the shell draw its prompt again
  terminal.focus()
})

terminal.onData(data => send({ type: 'input', data }))
terminal.onResize(({ cols, rows }) => send({ type: 'resize', cols, rows }))

const observer = new ResizeObserver(() => fit.fit())
onMounted(async () => {
  if (!machine.value) refresh().catch(() => {})
  await document.fonts.load('14px "JetBrains Mono"').catch(() => {})
  if (!screen.value) return
  terminal.open(screen.value)
  observer.observe(screen.value)
})
onBeforeUnmount(() => {
  observer.disconnect()
  terminal.dispose()
})
</script>

<template>
  <div class="flex h-[calc(100dvh-6.5rem)] flex-col px-4 pb-4 sm:px-6 lg:h-[calc(100dvh-4rem)]">
    <div class="flex items-center gap-3 py-3">
      <UButton color="neutral" variant="ghost" icon="i-lucide-arrow-left" to="/machines" :aria-label="t('machines.back')" />
      <h1 class="truncate text-xl font-bold text-highlighted">{{ machine?.name ?? t('machines.terminal') }}</h1>
      <p role="status" class="ml-auto text-toned">
        {{ !connected ? t('terminal.connecting') : agentOnline ? t('terminal.connected') : t('terminal.noAgent') }}
      </p>
    </div>
    <div class="min-h-0 flex-1 rounded-md bg-zinc-950 p-3">
      <div ref="screen" class="h-full" />
    </div>
  </div>
</template>
