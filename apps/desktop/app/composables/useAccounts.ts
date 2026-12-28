import { invoke } from '@tauri-apps/api/core'

export interface Account {
  id: string
  name: string
  domains: string[]
}

export function useAccounts() {
  const accounts = useState<Account[] | undefined>('accounts', () => undefined)
  const domains = computed(() => (accounts.value ?? []).flatMap(account => account.domains))

  async function refresh() {
    accounts.value = await invoke<Account[]>('accounts')
  }

  async function add(token: string) {
    await invoke('add_account', { token })
    await refresh()
  }

  /** Answers the addresses that are still in Cloudflare. */
  async function remove(id: string) {
    const left = await invoke<string[]>('remove_account', { id })
    await refresh()
    return left
  }

  return { accounts, domains, refresh, add, remove }
}
