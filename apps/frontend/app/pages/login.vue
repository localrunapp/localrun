<script setup lang="ts">
definePageMeta({ layout: 'access' })
const { t } = useI18n()
const { signIn } = useSession()
useHead({ title: () => t('access.signIn') })

const password = ref('')
const error = ref('')
const loading = ref(false)

async function submit() {
  error.value = ''
  loading.value = true
  try {
    await signIn(password.value)
    await navigateTo('/')
  }
  catch (failure) {
    error.value = (failure as { status?: number }).status === 401 ? t('access.wrongPassword') : errorMessage(failure)
  }
  finally {
    loading.value = false
  }
}
</script>

<template>
  <div>
    <h1 class="text-4xl font-bold tracking-tight text-highlighted">{{ t('access.signIn') }}</h1>
    <form class="mt-8 grid gap-5" @submit.prevent="submit">
      <input type="text" name="username" value="admin" autocomplete="username" hidden>
      <UFormField :label="t('access.password')" :error="error || undefined">
        <PasswordInput v-model="password" size="xl" autocomplete="current-password" autofocus required class="w-full" />
      </UFormField>
      <UButton type="submit" size="xl" block :loading="loading" class="font-bold">{{ t('access.signIn') }}</UButton>
    </form>
    <ULink to="/reset-password" class="mt-6 inline-block text-primary underline underline-offset-4">{{ t('access.forgot') }}</ULink>
  </div>
</template>
