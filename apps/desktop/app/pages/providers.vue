<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import type { Account } from '~/composables/useAccounts'

const OTHERS = ['ngrok', 'pinggy'] as const
const INSTALL_COMMAND = 'brew install cloudflared'

const { t } = useI18n()
const errorText = useErrorText()
const toast = useToast()
const { apps } = useApps()
const { accounts, refresh, remove } = useAccounts()
const cloudflared = ref<{ path: string, version: string | null } | null>()
const { connected, offerOf, refresh: refreshWays, disconnect } = useWays()
const removing = ref<Account>()
const busy = ref(false)

const addresses = (account: Account) => (apps.value ?? []).filter(({ host, provider }) =>
  host && provider === 'cloudflare' && account.domains.some(domain => host === domain || host.endsWith(`.${domain}`)))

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
  refreshWays()
  cloudflared.value = await invoke('cloudflared')
})
</script>

<template>
  <div class="flex h-full flex-col">
    <header class="px-6 pb-5 pt-8" data-tauri-drag-region>
      <h1 class="pointer-events-none text-2xl font-bold tracking-tight text-highlighted">{{ t('nav.providers') }}</h1>
    </header>
    <div class="min-h-0 flex-1 overflow-y-auto border-t border-accented px-6">
      <section class="grid max-w-4xl grid-cols-[8rem_1fr_auto] gap-6 border-b border-accented py-7">
        <h2 class="font-bold text-highlighted">Cloudflare</h2>
        <div class="min-w-0">
          <template v-if="cloudflared">
            <p class="text-highlighted">{{ t('providers.ready') }}</p>
            <p class="mt-1 font-mono text-sm text-toned" data-selectable>{{ cloudflared.path }} {{ cloudflared.version }}</p>
          </template>
          <template v-else-if="cloudflared === null">
            <p class="text-highlighted">{{ t('providers.missing') }}</p>
            <CodeBlock :text="INSTALL_COMMAND" class="mt-3 max-w-md" />
          </template>
          <p v-if="accounts && !accounts.length" class="mt-3 max-w-prose text-toned">{{ t('providers.emptyText') }}</p>
          <div v-for="account in accounts" :key="account.id" class="mt-5 border-t border-default pt-5">
            <div class="flex items-start justify-between gap-4">
              <h3 class="min-w-0 font-bold text-highlighted [overflow-wrap:anywhere]">{{ account.name }}</h3>
              <UButton color="neutral" variant="outline" size="sm" :label="t('providers.remove')" :aria-label="t('providers.removeName', { name: account.name })" @click="() => { removing = account }" />
            </div>
            <ul class="mt-2 space-y-2">
              <li v-for="domain in account.domains" :key="domain">
                <span class="font-mono text-highlighted">{{ domain }}</span>
                <p v-for="app in addresses(account).filter(({ host }) => host === domain || host!.endsWith(`.${domain}`))" :key="app.port" class="mt-1 text-sm">
                  <NuxtLink :to="`/apps/${app.port}`" class="font-mono text-primary underline-offset-4 hover:underline">{{ app.host }}</NuxtLink>
                  <span class="text-toned"> → {{ app.name }}</span>
                </p>
              </li>
            </ul>
          </div>
        </div>
        <ConnectAccount class="self-start" />
      </section>
      <section v-for="provider in OTHERS" :key="provider" class="grid max-w-4xl grid-cols-[8rem_1fr_auto] gap-6 border-b border-accented py-7">
        <h2 class="font-bold text-highlighted">{{ PROVIDERS[provider] }}</h2>
        <div class="min-w-0">
          <p class="text-highlighted">{{ connected?.[provider] ? t('providers.connected') : t(`providers.${provider}`) }}</p>
          <template v-if="provider === 'pinggy' && connected && !connected.pinggy_program">
            <p class="mt-3 text-toned">{{ t('notice.pinggyProgram') }}</p>
            <CodeBlock text="npm install -g pinggy" class="mt-2 max-w-md" />
          </template>
        </div>
        <UButton v-if="connected?.[provider]" color="neutral" variant="outline" class="self-start" :label="t('providers.remove')" :aria-label="t('providers.removeName', { name: PROVIDERS[provider] })" @click="() => { disconnect(provider) }" />
        <ConnectProvider v-else :provider="provider" class="self-start" />
      </section>
      <section class="max-w-4xl py-7">
        <h2 class="font-bold text-highlighted">{{ t('providers.offers') }}</h2>
        <table class="mt-3 w-full text-left text-sm">
          <thead class="text-toned">
            <tr class="border-b border-accented">
              <th class="py-2 pr-4 font-medium">{{ t('way.protocol') }}</th>
              <th v-for="(name, provider) in PROVIDERS" :key="provider" class="py-2 pr-4 font-medium">{{ name }}</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-default">
            <tr v-for="protocol in PROTOCOLS" :key="protocol">
              <th class="w-[34%] py-2.5 pr-4 font-normal text-toned"><strong class="text-highlighted">{{ protocol.toUpperCase() }}</strong> {{ t(`protocol.${protocol}`) }}</th>
              <td v-for="(_, provider) in PROVIDERS" :key="provider" class="py-2.5 pr-4" :class="offerOf(provider, protocol)?.plan === 'unavailable' ? 'text-toned' : 'text-highlighted'">
                {{ t(`plan.${offerOf(provider, protocol)?.plan ?? 'unavailable'}`) }}
              </td>
            </tr>
          </tbody>
        </table>
        <p class="mt-3 text-sm text-toned">{{ t('providers.checked') }}</p>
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
