<script setup lang="ts">
definePageMeta({ layout: 'access' })
const { t } = useI18n()
const { signIn } = useSession()
const ready = useState('setup-completed')
useHead({ title: () => t('setup.title') })

const password = ref('')
const confirmation = ref('')
const error = ref('')
const loading = ref(false)
const resetToken = ref('')

async function submit() {
  const problem = passwordProblem(password.value, confirmation.value)
  error.value = problem && t(problem)
  if (problem) return
  loading.value = true
  try {
    const { reset_token } = await $fetch<{ reset_token: string }>('/api/setup/complete', {
      method: 'POST',
      body: { new_password: password.value, new_password_confirmation: confirmation.value, installation_name: 'LocalRun' },
    })
    resetToken.value = reset_token
  }
  catch (failure) {
    error.value = errorMessage(failure)
  }
  finally {
    loading.value = false
  }
}

function download() {
  const link = document.createElement('a')
  link.href = URL.createObjectURL(new Blob([`${resetToken.value}\n`], { type: 'text/plain' }))
  link.download = 'localrun-reset-token.txt'
  link.click()
  URL.revokeObjectURL(link.href)
}

async function finish() {
  loading.value = true
  ready.value = true
  try {
    await signIn(password.value)
  }
  finally {
    await navigateTo('/')
  }
}
</script>

<template>
  <div v-if="!resetToken">
    <h1 class="text-4xl font-bold tracking-tight text-highlighted">{{ t('setup.title') }}</h1>
    <p class="mt-3 text-lg text-toned">{{ t('setup.intro') }}</p>
    <form class="mt-8 grid gap-5" novalidate @submit.prevent="submit">
      <input type="text" name="username" value="admin" autocomplete="username" hidden>
      <NewPassword v-model:password="password" v-model:confirmation="confirmation" />
      <p v-if="error" role="alert" class="font-medium text-error">{{ error }}</p>
      <UButton type="submit" size="xl" block :loading="loading" class="font-bold">{{ t('setup.submit') }}</UButton>
    </form>
  </div>
  <div v-else>
    <h1 class="text-4xl font-bold tracking-tight text-highlighted">{{ t('setup.saveToken') }}</h1>
    <p class="mt-3 text-lg text-toned">{{ t('setup.tokenNote') }}</p>
    <div class="mt-8 flex items-start rounded-md bg-zinc-950 text-white">
      <code class="min-w-0 flex-1 p-4 font-mono [overflow-wrap:anywhere]">{{ resetToken }}</code>
      <CopyButton :text="resetToken" :label="t('setup.copyToken')" size="lg" class="m-1.5 text-white hover:bg-white/15" />
    </div>
    <div class="mt-6 grid gap-3">
      <UButton size="xl" block color="neutral" variant="outline" icon="i-lucide-download" @click="download">{{ t('setup.download') }}</UButton>
      <UButton size="xl" block :loading="loading" class="font-bold" @click="finish">{{ t('setup.finish') }}</UButton>
    </div>
  </div>
</template>
