/**
 * Authenticated WebSocket URL of the backend.
 * NUXT_PUBLIC_WS_BASE_URL overrides the default, port 8000 of the current host.
 */
export function useBackendSocketUrl() {
  const config = useRuntimeConfig()
  const authStore = useAuthStore()

  return (endpoint) => {
    const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:'
    const base = config.public.wsBaseUrl || `${protocol}//${window.location.hostname}:8000`
    const url = new URL(endpoint, base)
    url.searchParams.set('token', authStore.getToken() || '')
    return url.toString()
  }
}
