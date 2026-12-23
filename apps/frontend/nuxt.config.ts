export default defineNuxtConfig({
  modules: ['@nuxt/ui', '@nuxtjs/i18n'],
  // Every screen needs a session, so there is nothing to gain from rendering on the server
  ssr: false,
  compatibilityDate: '2025-12-01',
  devtools: { enabled: false },
  css: ['~/assets/css/main.css'],
  runtimeConfig: {
    backendInternalUrl: process.env.BACKEND_INTERNAL_URL || 'http://localhost:8000', // NUXT_BACKEND_INTERNAL_URL at runtime
    public: {
      wsBaseUrl: '',
    },
  },
  app: {
    head: {
      title: 'LocalRun',
      titleTemplate: '%s · LocalRun',
      link: [{ rel: 'icon', href: '/favicon.png' }],
      meta: [{ name: 'robots', content: 'noindex' }],
    },
  },
  routeRules: {
    '/services/**': { redirect: '/' },
    '/analytics': { redirect: '/' },
    '/domains': { redirect: '/' },
    '/providers/**': { redirect: '/settings' },
    '/servers': { redirect: '/machines' },
  },
  // Fonts and icons are bundled: the portal has to work without internet access
  fonts: {
    families: [
      { name: 'Schibsted Grotesk', provider: 'google', weights: [400, 500, 600, 700, 800] },
      { name: 'JetBrains Mono', provider: 'google', weights: [400, 500, 700] },
    ],
  },
  icon: {
    provider: 'server',
    localApiEndpoint: '/_icons',
    fallbackToApi: false,
    clientBundle: {
      scan: true,
      // Used inside Nuxt UI components, where the scan does not look
      icons: ['lucide:check', 'lucide:chevron-down', 'lucide:loader-circle', 'lucide:x'],
    },
  },
  i18n: {
    strategy: 'no_prefix',
    defaultLocale: 'en',
    locales: [
      { code: 'en', language: 'en-US', name: 'English', file: 'en.json' },
      { code: 'es', language: 'es-419', name: 'Español', file: 'es.json' },
    ],
    detectBrowserLanguage: { useCookie: true, cookieKey: 'locale' },
  },
})
