<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import type { Account } from '~/composables/useAccounts'

const INSTALL_COMMAND = 'brew install cloudflared'

const { t } = useI18n()
const errorText = useErrorText()
const toast = useToast()
const { apps } = useApps()
const { accounts, refresh, remove } = useAccounts()
const cloudflared = ref<{ path: string, version: string | null } | null>()
const removing = ref<Account>()
const busy = ref(false)

const addresses = (account: Account) => (apps.value ?? []).filter(({ host }) =>
  host && account.domains.some(domain => host === domain || host.endsWith(`.${domain}`)))

async function confirmRemoval() {
  busy.value = true
  try {
    const left = await remove(removing.value!.id)
    if (left.length) toast.add({ title: t('providers.left'), description: left.join(', '), color: 'warning', duration: 15000 })
    removing.value = undefined
  }
  catch (error) {
    toast.add({ title: errorText(error), color: 'error' })
  }
  finally {
    busy.value = false
  }
}

onMounted(async () => {
  refresh()
  cloudflared.value = await invoke('cloudflared')
})
</script>

<template>
  <div class="flex h-full flex-col">
    <header class="flex items-center justify-between px-6 pb-5 pt-8" data-tauri-drag-region>
      <h1 class="pointer-events-none text-2xl font-bold tracking-tight text-highlighted">{{ t('nav.providers') }}</h1>
      <ConnectAccount />
    </header>
    <div class="min-h-0 flex-1 overflow-y-auto border-t border-accented px-6">
      <section v-for="account in accounts" :key="account.id" class="grid max-w-4xl grid-cols-[13rem_1fr_auto] gap-6 border-b border-accented py-7">
        <div class="min-w-0">
          <h2 class="font-bold text-highlighted [overflow-wrap:anywhere]">{{ account.name }}</h2>
          <p class="text-sm text-toned">Cloudflare</p>
        </div>
        <ul class="space-y-3">
          <li v-for="domain in account.domains" :key="domain">
            <span class="font-mono text-highlighted">{{ domain }}</span>
            <p v-for="app in addresses(account).filter(({ host }) => host === domain || host!.endsWith(`.${domain}`))" :key="app.port" class="mt-1 text-sm">
              <NuxtLink :to="`/apps/${app.port}`" class="font-mono text-primary underline-offset-4 hover:underline">{{ app.host }}</NuxtLink>
              <span class="text-toned"> → {{ app.name }}</span>
            </p>
          </li>
        </ul>
        <UButton color="neutral" variant="outline" class="self-start" :label="t('providers.remove')" @click="() => { removing = account }" />
      </section>
      <section v-if="accounts && !accounts.length" class="max-w-4xl border-b border-accented py-7">
        <h2 class="text-lg font-bold text-highlighted">{{ t('providers.empty') }}</h2>
        <p class="mt-1 max-w-prose text-toned">{{ t('providers.emptyText') }}</p>
      </section>
      <section class="grid max-w-4xl grid-cols-[13rem_1fr] gap-6 py-7">
        <div>
          <h2 class="font-bold text-highlighted">{{ t('providers.quick') }}</h2>
          <p class="text-sm text-toned">Cloudflare</p>
        </div>
        <div v-if="cloudflared">
          <p class="text-highlighted">{{ t('providers.ready') }}</p>
          <p class="mt-1 font-mono text-sm text-toned" data-selectable>{{ cloudflared.path }} {{ cloudflared.version }}</p>
        </div>
        <div v-else-if="cloudflared === null">
          <p class="text-highlighted">{{ t('providers.missing') }}</p>
          <CodeBlock :text="INSTALL_COMMAND" class="mt-3 max-w-md" />
        </div>
      </section>
    </div>

    <UModal
      :open="Boolean(removing)" :title="t('providers.removeTitle', { name: removing?.name })" :description="t('providers.removeText')"
      @update:open="value => { if (!value) removing = undefined }"
    >
      <template v-if="removing" #body>
        <ul v-if="addresses(removing).length" class="mb-5 font-mono text-sm text-highlighted">
          <li v-for="app in addresses(removing)" :key="app.port">{{ app.host }}</li>
        </ul>
        <div class="flex justify-end gap-2">
          <UButton color="neutral" variant="outline" :label="t('providers.cancel')" @click="() => { removing = undefined }" />
          <UButton color="error" :loading="busy" :label="t('providers.remove')" @click="confirmRemoval" />
        </div>
      </template>
    </UModal>
  </div>
</template>
