const REJECTED = 1008

/** Authenticated WebSocket that reconnects until the current scope is disposed. */
export function useSocket<T>(path: string, onMessage: (message: T) => void) {
  const { token } = useSession()
  const { public: { wsBaseUrl } } = useRuntimeConfig()
  const connected = ref(false)
  let socket: WebSocket | undefined
  let timer: ReturnType<typeof setTimeout> | undefined
  let attempts = 0
  let closed = false

  function open() {
    const protocol = location.protocol === 'https:' ? 'wss:' : 'ws:'
    const url = new URL(path, wsBaseUrl || `${protocol}//${location.hostname}:8000`)
    url.searchParams.set('token', token.value)
    socket = new WebSocket(url)
    socket.onopen = () => {
      connected.value = true
      attempts = 0
    }
    socket.onmessage = event => onMessage(JSON.parse(event.data))
    socket.onclose = ({ code }) => {
      connected.value = false
      if (closed || code === REJECTED) return
      timer = setTimeout(open, Math.min(1000 * 2 ** attempts++, 15000))
    }
  }

  function send(message: unknown) {
    if (socket?.readyState === WebSocket.OPEN) socket.send(JSON.stringify(message))
  }

  open()
  onScopeDispose(() => {
    closed = true
    clearTimeout(timer)
    socket?.close()
  })

  return { connected, send }
}
