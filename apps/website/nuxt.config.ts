export default defineNuxtConfig({
  modules: ['@nuxtjs/i18n', '@nuxt/icon'],

  css: ['~/assets/css/custom.css'],

  site: {
    name: 'LocalRun',
    url: process.env.NUXT_SITE_URL || 'https://localrun.app',
  },

  fonts: {
    families: [
      { name: 'Schibsted Grotesk', provider: 'google', weights: [400, 500, 600, 700, 800], global: true },
      { name: 'JetBrains Mono', provider: 'google', weights: [400, 500], global: true },
    ],
  },

  llms: { domain: process.env.NUXT_SITE_URL || 'https://localrun.app' },

  i18n: {
    defaultLocale: 'en',
    locales: [
      { code: 'en', name: 'English' },
      { code: 'es', name: 'Español' },
    ],
  },
})
