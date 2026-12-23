export type ProviderKey = 'cloudflare' | 'pinggy'

export interface Tunnel {
  id: string
  name: string
  host: string
  port: number
  protocol: string
  server_id: string | null
  status: string
  public_url: string | null
  provider_key: string
  tunnel_password: string | null
  started_at: string | null
  created_at: string
}

export interface TunnelInput {
  name: string
  port: number
  host: string
  server_id: string | null
  provider_key: string
  tunnel_password: string | null
}

const LOCAL_HOSTS = ['localhost', '127.0.0.1']

export function isLocalHost(host: string) {
  return LOCAL_HOSTS.includes(host)
}

export function tunnelTarget({ host, port }: Pick<Tunnel, 'host' | 'port'>) {
  return `${isLocalHost(host) ? 'localhost' : host}:${port}`
}

export function useTunnels() {
  const api = useApi()
  const tunnels = useState<Tunnel[]>('tunnels', () => [])
  const loaded = useState('tunnels-loaded', () => false)
  const busy = useState<Record<string, 'opening' | 'closing'>>('tunnels-busy', () => ({}))
  const failures = useState<Record<string, string>>('tunnels-failures', () => ({}))

  const live = computed(() => tunnels.value.filter(tunnel => tunnel.status === 'running'))

  async function refresh() {
    const list = await api<Tunnel[]>('/services')
    tunnels.value = list.sort((first, second) => second.created_at.localeCompare(first.created_at))
    loaded.value = true
  }

  /** Compares the saved state with the containers that are really running. */
  async function sync() {
    await api('/services/sync', { method: 'POST' })
    await refresh()
  }

  async function change(id: string, state: 'opening' | 'closing', action: () => Promise<unknown>) {
    busy.value = { ...busy.value, [id]: state }
    const { [id]: _previous, ...otherFailures } = failures.value
    failures.value = otherFailures
    try {
      await action()
    }
    catch (error) {
      failures.value = { ...failures.value, [id]: errorMessage(error) }
    }
    finally {
      await refresh().catch(() => {})
      const { [id]: _done, ...others } = busy.value
      busy.value = others
    }
  }

  const call = (id: string, action: string) => api(`/services/${id}/${action}`, { method: 'POST' })
  const start = (id: string) => change(id, 'opening', () => call(id, 'start'))
  const stop = (id: string) => change(id, 'closing', () => call(id, 'stop'))

  async function publish(input: TunnelInput) {
    const tunnel = await api<Tunnel>('/services', { method: 'POST', body: { ...input, protocol: 'http' } })
    tunnels.value = [tunnel, ...tunnels.value]
    await start(tunnel.id)
  }

  /** The container is found by port and provider, so a live tunnel is closed before changing them. */
  async function update(tunnel: Tunnel, changes: Partial<TunnelInput>, restart: boolean) {
    const save = () => api(`/services/${tunnel.id}`, { method: 'PUT', body: changes })
    if (!restart) {
      await save()
      return refresh()
    }
    await change(tunnel.id, 'opening', async () => {
      await call(tunnel.id, 'stop')
      await save()
      await call(tunnel.id, 'start')
    })
  }

  async function remove(id: string) {
    await api(`/services/${id}`, { method: 'DELETE' })
    await refresh()
  }

  return { tunnels, loaded, live, busy, failures, refresh, sync, start, stop, publish, update, remove }
}
