import { invoke } from '@tauri-apps/api/core'

export type Provider = 'cloudflare' | 'ngrok' | 'pinggy'
export type Protocol = 'http' | 'tcp' | 'tls' | 'udp'

export interface Way {
  provider: Provider
  protocol: Protocol
  /** Reserved in ngrok. */
  address: string | null
}

export interface Offer {
  provider: Provider
  protocol: Protocol
  plan: 'free' | 'hour' | 'account' | 'card' | 'paid' | 'unavailable'
  missing: 'account' | 'program' | null
}

interface Connected {
  ngrok: boolean
  pinggy: boolean
  pinggy_program: boolean
}

export const PROTOCOLS: Protocol[] = ['http', 'tcp', 'tls', 'udp']
export const PROVIDERS: Record<Provider, string> = { cloudflare: 'Cloudflare', ngrok: 'ngrok', pinggy: 'Pinggy' }

/** How apps can go out to the internet from this machine. */
export function useWays() {
  const offers = useState<Offer[]>('offers', () => [])
  const connected = useState<Connected | undefined>('connected', () => undefined)

  async function refresh() {
    const [found, state] = await Promise.all([invoke<Offer[]>('offers'), invoke<Connected>('providers')])
    offers.value = found
    connected.value = state
  }

  const offerOf = (provider: Provider, protocol: Protocol) =>
    offers.value.find(offer => offer.provider === provider && offer.protocol === protocol)

  async function connect(provider: Provider, token: string) {
    await invoke('connect_provider', { provider, token })
    await refresh()
  }

  async function disconnect(provider: Provider) {
    await invoke('disconnect_provider', { provider })
    await refresh()
  }

  return { offers, connected, refresh, offerOf, connect, disconnect }
}
