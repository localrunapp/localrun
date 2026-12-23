export function useSiteCopy() {
  const { locale } = useDocusI18n()
  return computed(() => siteCopy[locale.value as keyof typeof siteCopy] || siteCopy.en)
}
