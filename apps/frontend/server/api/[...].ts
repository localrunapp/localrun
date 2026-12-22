/**
 * Proxies /api/* to the backend, in development and in production.
 *
 * The backend serves most routes without the /api prefix; the ones listed here keep it.
 */
const PREFIXED_ROUTES = ['/api/metrics', '/api/v1']

export default defineEventHandler((event) => {
  const { backendInternalUrl } = useRuntimeConfig(event)
  const keepsPrefix = PREFIXED_ROUTES.some((route) => event.path.startsWith(`${route}/`))
  const path = keepsPrefix ? event.path : event.path.replace(/^\/api/, '')

  return proxyRequest(event, `${backendInternalUrl}${path}`)
})
