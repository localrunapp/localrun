/** Current time in milliseconds, refreshed often enough to count minutes. */
export function useNow() {
  const now = ref(Date.now())
  const timer = setInterval(() => now.value = Date.now(), 15000)
  onScopeDispose(() => clearInterval(timer))
  return now
}
