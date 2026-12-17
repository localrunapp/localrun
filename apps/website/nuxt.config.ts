export default defineNuxtConfig({
  modules: ['@nuxtjs/i18n', '@nuxt/icon'],

  css: ['~/assets/css/custom.css'],

  i18n: {
    defaultLocale: 'en',
    locales: [{
      code: 'en',
      name: 'English',
    }, {
      code: 'es',
      name: 'Español',
    }],
  },
})