<script setup lang="ts">
definePageMeta({ layout: 'access' })
const { t } = useI18n()
const { signIn } = useSession()
useHead({ title: () => t('reset.title') })

const resetToken = ref('')
const password = ref('')
const confirmation = ref('')
const error = ref('')
const loading = ref(false)

async function submit() {
  const problem = resetToken.value.trim() ? passwordProblem(password.value, confirmation.value) : 'reset.missingToken'
  error.value = problem && t(problem)
  if (problem) return
  loading.value = true
  try {
    await $fetch('/api/auth/reset-password', {
      method: 'POST',
      headers: { 'X-Reset-Token': resetToken.value.trim() },
      body: { new_password: password.value },
    })
    await signIn(password.value)
    await navigateTo('/')
  }
  catch (failure) {
    error.value = errorMessage(failure)
  }
  finally {
    loading.value = false
  }
}
</script>

<template>
  <div>
    <h1 class="text-4xl font-bold tracking-tight text-highlighted">{{ t('reset.title') }}</h1>
    <p class="mt-3 text-lg text-toned">{{ t('reset.intro') }}</p>
    <form class="mt-8 grid gap-5" novalidate @submit.prevent="submit">
      <UFormField :label="t('reset.token')">
        <UInput v-model="resetToken" size="xl" autocomplete="off" spellcheck="false" class="w-full" :ui="{ base: 'font-mono' }" />
      </UFormField>
      <NewPassword v-model:password="password" v-model:confirmation="confirmation" />
      <p v-if="error" role="alert" class="font-medium text-error">{{ error }}</p>
      <UButton type="submit" size="xl" block :loading="loading" class="font-bold">{{ t('reset.submit') }}</UButton>
    </form>
    <ULink to="/" class="mt-6 inline-block text-primary underline underline-offset-4">{{ t('reset.back') }}</ULink>
  </div>
</template>
