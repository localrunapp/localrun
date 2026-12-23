const COOKIE = 'jwt'

function readCookie(): string {
  return document.cookie.split('; ').find(item => item.startsWith(`${COOKIE}=`))?.slice(COOKIE.length + 1) ?? ''
}

function expiresAt(token: string): number {
  try {
    return JSON.parse(atob(token.split('.')[1]!)).exp * 1000
  }
  catch {
    return 0
  }
}

export function useSession() {
  const token = useState('session-token', readCookie)
  const signedIn = computed(() => expiresAt(token.value) > Date.now())

  function save(value: string) {
    const maxAge = Math.floor((expiresAt(value) - Date.now()) / 1000)
    // Portals are often opened over plain HTTP on the local network
    const secure = location.protocol === 'https:' ? '; secure' : ''
    document.cookie = `${COOKIE}=${value}; path=/; max-age=${maxAge}; samesite=lax${secure}`
    token.value = value
  }

  function clear() {
    document.cookie = `${COOKIE}=; path=/; max-age=0`
    token.value = ''
  }

  async function signIn(password: string) {
    const { access_token } = await $fetch<{ access_token: string }>('/api/auth/login', { method: 'POST', body: { password } })
    save(access_token)
  }

  async function signOut() {
    clear()
    await navigateTo('/login')
  }

  return { token, signedIn, signIn, signOut }
}
