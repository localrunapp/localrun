<script setup lang="ts">
const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const { tunnels, publish } = useTunnels()
const { machines } = useMachines()

const port = ref<number | undefined>(Number(route.query.port) || undefined)
const name = ref(String(route.query.name ?? ''))
const machineId = ref(String(route.query.machine ?? ''))
const provider = ref<ProviderKey>('cloudflare')
const password = ref('')
const protect = ref(false)
const error = ref('')
const portInput = useTemplateRef('portInput')

const providers = computed(() => [
  { key: 'cloudflare' as const, label: 'Cloudflare', note: t('composer.cloudflareNote') },
  { key: 'pinggy' as const, label: 'Pinggy', note: t('composer.pinggyNote') },
])
const providerNote = computed(() => providers.value.find(item => item.key === provider.value)!.note)

const remoteMachines = computed(() => machines.value.filter(machine => !machine.is_local))
const LOCAL = 'local'
const machineOptions = computed(() => [
  { value: LOCAL, label: t('composer.thisMachine') },
  ...remoteMachines.value.map(({ id, name: label }) => ({ value: id, label })),
])
const remote = computed(() => remoteMachines.value.find(machine => machine.id === machineId.value))
const machineChoice = computed({
  get: () => remote.value?.id ?? LOCAL,
  set: value => machineId.value = value === LOCAL ? '' : value,
})
const host = computed(() => remote.value ? machineAddress(remote.value) : 'localhost')

function findProblem() {
  if (!port.value || !Number.isInteger(port.value) || port.value < 1 || port.value > 65535) return t('composer.badPort')
  const taken = tunnels.value.find(tunnel => tunnelTarget(tunnel) === tunnelTarget({ host: host.value, port: port.value! }))
  if (taken) return t('composer.taken', { name: taken.name })
  if (protect.value && !password.value) return t('composer.missingPassword')
  return ''
}

async function submit() {
  error.value = findProblem()
  if (error.value) return portInput.value?.focus()
  const input: TunnelInput = {
    name: name.value.trim() || t('composer.defaultName', { port: port.value! }),
    port: port.value!,
    host: host.value,
    server_id: remote.value?.id ?? null,
    provider_key: provider.value,
    tunnel_password: protect.value ? password.value : null,
  }
  try {
    const opening = publish(input)
    port.value = undefined
    name.value = ''
    password.value = ''
    protect.value = false
    router.replace({ query: {} })
    await opening
  }
  catch (failure) {
    error.value = errorMessage(failure)
  }
}
</script>

<template>
  <form class="grid lg:grid-cols-2" novalidate @submit.prevent="submit">
    <div class="px-4 pb-8 pt-8 sm:px-6 lg:pb-12 lg:pt-14">
      <div class="flex items-center lg:h-15">
        <label class="flex min-w-0 items-baseline font-mono text-3xl font-medium text-highlighted sm:text-4xl xl:text-5xl">
          <span class="truncate">{{ host }}:</span>
          <input
            ref="portInput"
            v-model.number="port"
            type="text" inputmode="numeric" maxlength="5" autocomplete="off" autofocus
            placeholder="3000"
            :aria-label="t('composer.port')"
            :aria-invalid="Boolean(error)"
            aria-describedby="composer-error"
            class="w-[5.4ch] border-b-4 border-inverted bg-transparent pb-1 placeholder:text-dimmed focus:border-primary focus:outline-none"
          >
        </label>
        <div class="wire ml-6 hidden min-w-8 flex-1 text-primary lg:-mr-6 lg:block" :data-live="Boolean(port)" :class="{ 'opacity-40': !port }" aria-hidden="true" />
      </div>
      <p id="composer-error" role="alert" class="mt-3 min-h-6 font-medium text-error">{{ error }}</p>

      <div class="mt-2 flex max-w-xl flex-wrap items-center gap-x-5 gap-y-4">
        <div role="group" :aria-label="t('composer.provider')" class="flex">
          <button
            v-for="item in providers"
            :key="item.key"
            type="button"
            :aria-pressed="provider === item.key"
            class="border-2 border-inverted px-3 py-1.5 font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary first:rounded-l-md first:border-r-0 last:rounded-r-md"
            :class="provider === item.key ? 'bg-inverted text-inverted' : 'text-highlighted hover:bg-accented'"
            @click="provider = item.key"
          >
            {{ item.label }}
          </button>
        </div>
        <USwitch v-model="protect" :label="t('composer.protect')" />
      </div>
      <p class="mt-3 text-toned">{{ providerNote }}</p>

      <div class="mt-5 grid max-w-xl gap-4 sm:grid-cols-2">
        <UFormField v-if="protect" :label="t('composer.password')">
          <PasswordInput v-model="password" autocomplete="new-password" maxlength="100" class="w-full" />
        </UFormField>
        <UFormField :label="t('composer.name')" :hint="t('composer.optional')">
          <UInput v-model="name" maxlength="255" class="w-full" />
        </UFormField>
        <UFormField v-if="remoteMachines.length" :label="t('composer.machine')">
          <USelect v-model="machineChoice" :items="machineOptions" class="w-full" />
        </UFormField>
      </div>
    </div>

    <div class="bg-internet px-4 py-6 text-on-internet sm:px-6 lg:bg-transparent lg:px-0 lg:pb-12 lg:pt-14">
      <div class="flex items-center lg:h-15">
        <div class="wire hidden w-10 lg:block" :data-live="Boolean(port)" :class="{ 'opacity-40': !port }" aria-hidden="true" />
        <button
          type="submit"
          class="w-full rounded-md bg-on-internet px-8 py-3.5 text-xl font-bold text-white hover:bg-on-internet/85 focus-visible:outline-4 focus-visible:outline-offset-4 focus-visible:outline-on-internet sm:w-auto"
        >
          {{ t('composer.publish') }}
        </button>
      </div>
      <p class="mt-4 max-w-sm text-internet-soft lg:ml-10">{{ t('composer.hint') }}</p>
    </div>
  </form>
</template>
