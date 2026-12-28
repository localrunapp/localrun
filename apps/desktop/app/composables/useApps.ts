import { invoke } from '@tauri-apps/api/core'

export type Health = 'works' | 'app' | 'name' | 'tunnel' | 'unknown'

export interface App {
  name: string
  runs_on: string
  source: 'process' | 'docker'
  pid: number | null
  folder: string | null
  port: number
  running: boolean
  visibility: 'private' | 'opening' | 'internet'
  url: string | null
  /** It opens again after it was lost. */
  reopening: boolean
  /** The address of its own that it has in an account. */
  host: string | null
  provider: Provider
  protocol: Protocol
  published_at: number | null
  /** When the provider closes it, if its plan has a limit. */
  closes_at: number | null
  /** Missing until the first check ends. */
  health: Health | null
  checked_at: number | null
}

export interface TunnelEvent {
  id: number
  at: number
  kind: 'published' | 'closed' | 'failed' | 'lost' | 'down' | 'up' | 'reopened'
  who: 'user' | 'agent'
  app: string
  port: number
  detail: string | null
}

const REFRESH_EVERY = 3000

export const fails = (health: Health | null) => health === 'app' || health === 'name' || health === 'tunnel'

let latest = 0

export function useApps() {
  const apps = useState<App[] | undefined>('apps', () => undefined)
  const events = useState<TunnelEvent[]>('events', () => [])
  const failures = useState<Record<number, string>>('failures', () => ({}))
  const toast = useToast()
  const { t } = useI18n()

  const published = computed(() => (apps.value ?? []).filter(app => app.visibility === 'internet'))

  const failing = computed(() => published.value.filter(app => fails(app.health)))

  async function refresh() {
    const request = ++latest
    const found = await invoke<App[]>('apps')
    const history = await invoke<TunnelEvent[]>('events')
    // A newer answer is already on the screen
    if (request !== latest) return
    apps.value = found
    events.value = history
  }

  function mark(port: number, change: Partial<App>) {
    apps.value = apps.value?.map(app => app.port === port ? { ...app, ...change } : app)
  }

  /** Answers whether the app has an address now. The way is remembered. */
  async function publish(port: number, way?: Way) {
    const { [port]: _, ...others } = failures.value
    failures.value = others
    mark(port, { visibility: 'opening' })
    try {
      const copied = await invoke<boolean>('publish', { port, way: way ?? null })
      if (copied) toast.add({ title: t('app.copied'), icon: 'i-lucide-check', color: 'success', duration: 2500 })
      return true
    }
    catch (error) {
      if (error !== 'Cancelled') failures.value = { ...failures.value, [port]: String(error) }
      return false
    }
    finally {
      await refresh()
    }
  }

  async function unpublish(port: number) {
    mark(port, { visibility: 'private', url: null })
    await invoke('unpublish', { port })
    await refresh()
  }

  return { apps, published, failing, events, failures, refresh, publish, unpublish }
}

/** Keeps the list current while the window is visible. */
export function useRefresh() {
  const { refresh } = useApps()
  const refreshIfVisible = () => {
    if (!document.hidden) refresh()
  }
  let timer: ReturnType<typeof setInterval>
  onMounted(() => {
    refresh()
    timer = setInterval(refreshIfVisible, REFRESH_EVERY)
    document.addEventListener('visibilitychange', refreshIfVisible)
  })
  onBeforeUnmount(() => {
    clearInterval(timer)
    document.removeEventListener('visibilitychange', refreshIfVisible)
  })
}
