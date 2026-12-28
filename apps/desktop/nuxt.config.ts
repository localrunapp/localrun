export default defineNuxtConfig({
  compatibilityDate: '2025-12-01',
  ssr: false,
  modules: ['@nuxt/ui', '@nuxtjs/i18n'],
  css: ['~/assets/css/main.css'],
  devtools: { enabled: false },
  telemetry: false,
  app: { head: { title: 'LocalRun' } },
  components: [{ path: '~/components', pathPrefix: false }],
  // The window has no server and must work without internet access
  icon: {
    provider: 'none',
    fallbackToApi: false,
    clientBundle: {
      scan: true,
      icons: ['lucide:check', 'lucide:chevron-down', 'lucide:loader-circle', 'lucide:x'],
    },
  },
  fonts: {
    families: [
      { name: 'Schibsted Grotesk', provider: 'google', weights: ['400 900'] },
      { name: 'JetBrains Mono', provider: 'google', weights: ['400 800'] },
    ],
  },
  i18n: {
    strategy: 'no_prefix',
    defaultLocale: 'en',
    detectBrowserLanguage: false,
    locales: [
      { code: 'en', name: 'English', file: 'en.json' },
      { code: 'es', name: 'Español', file: 'es.json' },
    ],
  },
  nitro: { prerender: { crawlLinks: false, routes: ['/'] } },
})
