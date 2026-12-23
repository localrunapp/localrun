interface ApiOptions {
  method?: 'GET' | 'POST' | 'PUT' | 'DELETE'
  body?: object
}

export function errorMessage(error: unknown): string {
  const { data, message } = error as { data?: { detail?: unknown }, message?: string }
  if (typeof data?.detail === 'string') return data.detail
  if (Array.isArray(data?.detail)) return data.detail.map(item => item.msg).join('. ')
  return message ?? String(error)
}

export function useApi() {
  const { token, signOut } = useSession()

  return <T>(path: string, { method = 'GET', body }: ApiOptions = {}) =>
    $fetch<T>(`/api${path}`, {
      method,
      body: body as Record<string, unknown> | undefined,
      headers: { Authorization: `Bearer ${token.value}` },
      async onResponseError({ response }) {
        if (response.status === 401) await signOut()
      },
    })
}
