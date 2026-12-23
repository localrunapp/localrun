export interface Machine {
  id: string
  name: string
  host: string
  network_ip: string | null
  os_type: string | null
  is_local: boolean
  agent_status: string
}

export interface MachineStats {
  cpu_percent?: number
  memory_percent?: number
  disk_percent?: number
}

export interface FoundApp {
  port: number
  name: string
}

export interface DetectedService {
  port: number
  name?: string
  service?: string
  docker?: { name?: string } | null
  process?: { name?: string } | null
}

export function machineAddress(machine: Machine) {
  return machine.is_local ? 'localhost' : machine.network_ip || machine.host
}

export function toFoundApps(services: DetectedService[]): FoundApp[] {
  return services
    .map(({ port, name, service, docker, process }) => ({
      port,
      name: docker?.name || (!service?.startsWith('Unknown') && service) || process?.name || name || '',
    }))
    .sort((first, second) => first.port - second.port)
}

export function useMachines() {
  const api = useApi()
  const machines = useState<Machine[]>('machines', () => [])
  const loaded = useState('machines-loaded', () => false)

  async function refresh() {
    const list = await api<Machine[]>('/servers')
    machines.value = list.sort((first, second) => Number(second.is_local) - Number(first.is_local))
    loaded.value = true
  }

  async function add(body: { name: string, host: string }) {
    await api('/servers', { method: 'POST', body })
    await refresh()
  }

  async function rename(id: string, name: string) {
    await api(`/servers/${id}`, { method: 'PUT', body: { name } })
    await refresh()
  }

  async function remove(id: string) {
    await api(`/servers/${id}`, { method: 'DELETE' })
    await refresh()
  }

  const scan = (id: string) => api(`/servers/${id}/scan`, { method: 'POST' })

  return { machines, loaded, refresh, add, rename, remove, scan }
}
