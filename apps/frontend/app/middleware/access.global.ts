const PUBLIC_PAGES = ['/login', '/reset-password', '/offline']

export default defineNuxtRouteMiddleware(async (to) => {
  const ready = useState('setup-completed', () => false)
  const { signedIn } = useSession()

  if (!ready.value && to.path !== '/offline') {
    try {
      const status = await $fetch<{ setup_completed: boolean }>('/api/setup/status', { timeout: 5000 })
      ready.value = status.setup_completed
    }
    catch {
      return navigateTo('/offline')
    }
    if (!ready.value) return to.path === '/setup' ? undefined : navigateTo('/setup')
  }

  // The setup page shows the reset token after completing it, and leaves by itself
  if (to.path === '/setup') return navigateTo('/')
  if (!signedIn.value && !PUBLIC_PAGES.includes(to.path)) return navigateTo('/login')
  if (signedIn.value && to.path === '/login') return navigateTo('/')
})
