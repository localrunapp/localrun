export type Language = 'en' | 'es'

const KEY = 'localrun-language'

function initialLanguage(): Language {
  const saved = localStorage.getItem(KEY)
  if (saved === 'en' || saved === 'es') return saved
  return navigator.language.startsWith('es') ? 'es' : 'en'
}

export function usePreferences() {
  const language = useState<Language>('language', initialLanguage)

  function setLanguage(value: Language) {
    localStorage.setItem(KEY, value)
    language.value = value
  }

  return { language, setLanguage }
}
