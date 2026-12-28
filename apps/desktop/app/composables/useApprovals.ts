import { invoke } from '@tauri-apps/api/core'

export interface Approval {
  id: number
  app: string
  port: number
  host: string | null
  provider: Provider
  protocol: Protocol
}

const ASK_EVERY = 1000

/** What AI agents want to publish. */
export function useApprovals() {
  const approvals = ref<Approval[]>([])

  async function refresh() {
    approvals.value = await invoke<Approval[]>('approvals')
  }

  async function answer(id: number, allowed: boolean) {
    await invoke('answer_approval', { id, allowed })
    await refresh()
  }

  let timer: ReturnType<typeof setInterval>
  onMounted(() => {
    refresh()
    timer = setInterval(refresh, ASK_EVERY)
  })
  onBeforeUnmount(() => clearInterval(timer))

  return { approvals, answer }
}
