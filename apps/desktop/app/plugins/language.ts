export default defineNuxtPlugin(async (nuxtApp) => {
  const { language } = usePreferences()
  watch(language, value => nuxtApp.$i18n.setLocale(value))
  await nuxtApp.$i18n.setLocale(language.value)
})
